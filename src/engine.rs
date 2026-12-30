//! The DM processing loop: poll, score, decide, reply, block, hold, log cost.

use std::collections::HashMap;

use crate::cost;
use crate::drafter::{DraftContext, ReplyDrafter, RulesDrafter};
use crate::model::{IncomingMessage, SenderProfile};
use crate::policy::{Decision, Policy, decide, is_opt_out};
use crate::rules::classify;
use crate::store::Store;

/// Boundary to the X API. Implemented by `xapi::HttpXApi`; faked in tests.
pub trait XApi {
    fn poll_messages(&self) -> Result<Vec<IncomingMessage>, String>;
    fn get_profile(&self, sender_id: &str) -> Result<SenderProfile, String>;
    /// Send a reply in a conversation. Returns the new DM event ID.
    fn send_reply(&self, conversation_id: &str, text: &str) -> Result<String, String>;
    fn block_user(&self, user_id: &str) -> Result<(), String>;
}

#[derive(Debug, Clone)]
pub struct EngineConfig {
    /// Our own X user ID. Messages from this ID are ignored.
    pub my_user_id: String,
    pub policy: Policy,
    /// When true, no replies or blocks are sent to X. Reads still happen.
    pub dry_run: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CycleReport {
    pub received: u32,
    pub replied: u32,
    pub held: u32,
    pub blocked: u32,
    pub opted_out: u32,
    pub skipped: u32,
    pub cost_micros: i64,
}

pub struct Engine<'a> {
    api: &'a dyn XApi,
    drafter: &'a dyn ReplyDrafter,
    store: &'a mut Store,
    cfg: EngineConfig,
}

/// A reply must not contain links or off-X chat invites.
pub fn is_safe_reply(text: &str) -> bool {
    let t = text.trim();
    if t.is_empty() {
        return false;
    }
    let lower = t.to_lowercase();
    const BAD: &[&str] = &[
        "http://", "https://", "www.", "t.me/", "wa.me/", "telegram", "whatsapp", "bit.ly",
        "tinyurl", "cutt.ly",
    ];
    !BAD.iter().any(|b| lower.contains(b))
}

impl<'a> Engine<'a> {
    pub fn new(
        api: &'a dyn XApi,
        drafter: &'a dyn ReplyDrafter,
        store: &'a mut Store,
        cfg: EngineConfig,
    ) -> Self {
        Self {
            api,
            drafter,
            store,
            cfg,
        }
    }

    /// Poll X for recent DM events and process each one.
    pub fn run_cycle(&mut self) -> Result<CycleReport, String> {
        let messages = self.api.poll_messages()?;
        self.process(messages)
    }

    /// Process a list of polled messages. Public so a cycle can be fed from a file in tests.
    pub fn process(&mut self, messages: Vec<IncomingMessage>) -> Result<CycleReport, String> {
        let mut report = CycleReport::default();
        let mut profiles: HashMap<String, SenderProfile> = HashMap::new();

        for msg in messages {
            report.received += 1;
            // Every returned event is billed as a read.
            self.add_cost("read-dm-event", cost::READ_DM_EVENT, &mut report)?;

            if msg.sender_id == self.cfg.my_user_id {
                report.skipped += 1;
                continue;
            }
            let scoring = {
                let profile = if let Some(p) = profiles.get(&msg.sender_id) {
                    p.clone()
                } else {
                    let p = match self.api.get_profile(&msg.sender_id) {
                        Ok(p) => {
                            self.add_cost("read-user", cost::READ_USER, &mut report)?;
                            p
                        }
                        Err(_) => SenderProfile {
                            id: msg.sender_id.clone(),
                            username: msg.sender_username.clone(),
                            ..Default::default()
                        },
                    };
                    profiles.insert(msg.sender_id.clone(), p.clone());
                    p
                };
                classify(&profile, &msg.text)
            };

            let is_new = self
                .store
                .save_message(&msg, scoring.verdict, scoring.score, &scoring.signals)
                .map_err(|e| format!("store error: {e}"))?;
            if !is_new {
                report.skipped += 1;
                continue;
            }

            if self
                .store
                .is_blocked(&msg.sender_id)
                .map_err(|e| format!("store error: {e}"))?
            {
                report.skipped += 1;
                continue;
            }

            // Opt-out wins over everything else.
            if is_opt_out(&msg.text) {
                self.store
                    .mark_opt_out(&msg.sender_id)
                    .map_err(|e| format!("store error: {e}"))?;
                let ack = RulesDrafter::default().templates.opt_out_ack.clone();
                if let Err(e) = self.send_or_record(&msg, &ack, "rules", &mut report) {
                    self.failed(&msg, &e, &mut report)?;
                }
                report.opted_out += 1;
                continue;
            }
            if self
                .store
                .is_opted_out(&msg.sender_id)
                .map_err(|e| format!("store error: {e}"))?
            {
                report.skipped += 1;
                continue;
            }

            let allowlisted = self
                .store
                .is_allowlisted(&msg.sender_username)
                .map_err(|e| format!("store error: {e}"))?;
            let replies_so_far = self
                .store
                .replies_sent_to(&msg.sender_id)
                .map_err(|e| format!("store error: {e}"))?;

            match decide(allowlisted, &scoring, replies_so_far, &self.cfg.policy) {
                Decision::Reply => {
                    let text = self.draft_safe(&msg)?;
                    if let Err(e) = self.send_or_record(&msg, &text.text, &text.via, &mut report) {
                        self.failed(&msg, &e, &mut report)?;
                    } else {
                        report.replied += 1;
                    }
                }
                Decision::OptOut => {
                    // decide() does not return OptOut today; opt-out is handled above.
                    self.store
                        .mark_opt_out(&msg.sender_id)
                        .map_err(|e| format!("store error: {e}"))?;
                    report.opted_out += 1;
                }
                Decision::HoldForReview => {
                    self.store
                        .mark_review(&msg.sender_id)
                        .map_err(|e| format!("store error: {e}"))?;
                    report.held += 1;
                }
                Decision::BlockAndIgnore => {
                    let mut blocked = Ok(());
                    if !self.cfg.dry_run {
                        blocked = self.api.block_user(&msg.sender_id);
                    }
                    match blocked {
                        Ok(()) => {
                            if !self.cfg.dry_run {
                                self.add_cost("block-user", cost::BLOCK_USER, &mut report)?;
                            }
                            self.store
                                .mark_blocked(&msg.sender_id)
                                .map_err(|e| format!("store error: {e}"))?;
                            report.blocked += 1;
                        }
                        Err(e) => {
                            // Do not mark the sender blocked when the X call failed.
                            self.failed(&msg, &format!("block failed: {e}"), &mut report)?;
                        }
                    }
                }
            }
        }
        Ok(report)
    }

    fn draft_safe(&self, msg: &IncomingMessage) -> Result<crate::drafter::DraftedReply, String> {
        let stored = self
            .store
            .messages_for(&msg.sender_id)
            .map_err(|e| format!("store error: {e}"))?;
        // History is everything stored before the current message.
        let history: Vec<String> = stored
            .iter()
            .rev()
            .skip(1)
            .rev()
            .map(|m| m.text.clone())
            .collect();
        let first_reply = self
            .store
            .replies_sent_to(&msg.sender_id)
            .map_err(|e| format!("store error: {e}"))?
            == 0;
        let ctx = DraftContext {
            sender: &msg.sender_username,
            message: &msg.text,
            history: &history,
            first_reply,
        };
        match self.drafter.draft(&ctx) {
            Ok(reply) if is_safe_reply(&reply.text) => Ok(reply),
            _ => RulesDrafter::default().draft(&ctx),
        }
    }

    /// A send or block call failed. Hold the sender for review so a human sees it.
    /// The message is already stored, so a later poll will not retry it.
    fn failed(&mut self, msg: &IncomingMessage, err: &str, report: &mut CycleReport) -> Result<(), String> {
        eprintln!("warning: {} for sender {}: {err}", msg.event_id, msg.sender_id);
        self.store
            .mark_review(&msg.sender_id)
            .map_err(|e| format!("store error: {e}"))?;
        report.held += 1;
        Ok(())
    }

    fn send_or_record(
        &mut self,
        msg: &IncomingMessage,
        text: &str,
        via: &str,
        report: &mut CycleReport,
    ) -> Result<(), String> {
        if !self.cfg.dry_run {
            self.api
                .send_reply(&msg.conversation_id, text)
                .map_err(|e| format!("send failed: {e}"))?;
            // Only a real send costs money.
            self.add_cost("send-dm", cost::SEND_DM, report)?;
        }
        self.store
            .record_reply(&msg.sender_id, text, via, self.cfg.dry_run)
            .map_err(|e| format!("store error: {e}"))?;
        Ok(())
    }

    fn add_cost(&mut self, item: &str, micros: i64, report: &mut CycleReport) -> Result<(), String> {
        self.store
            .add_cost(item, micros)
            .map_err(|e| format!("store error: {e}"))?;
        report.cost_micros += micros;
        Ok(())
    }
}
