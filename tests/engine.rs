use std::cell::RefCell;

use xguard::cost;
use xguard::drafter::{DraftContext, DraftedReply, ReplyDrafter};
use xguard::engine::{CycleReport, Engine, EngineConfig, XApi};
use xguard::model::{IncomingMessage, SenderProfile};
use xguard::policy::Policy;
use xguard::store::Store;

fn msg(id: &str, sender: &str, text: &str) -> IncomingMessage {
    IncomingMessage {
        event_id: id.into(),
        conversation_id: format!("conv-{sender}"),
        sender_id: sender.into(),
        sender_username: format!("user{sender}"),
        text: text.into(),
        created_at: Some("2026-12-30T10:00:00Z".into()),
    }
}

#[derive(Default)]
struct FakeX {
    inbox: RefCell<Vec<IncomingMessage>>,
    sent: RefCell<Vec<(String, String)>>,
    blocked: RefCell<Vec<String>>,
    profiles: RefCell<std::collections::HashMap<String, SenderProfile>>,
}

impl FakeX {
    fn with(messages: Vec<IncomingMessage>) -> Self {
        let x = Self::default();
        *x.inbox.borrow_mut() = messages;
        x
    }

}

impl XApi for FakeX {
    fn poll_messages(&self) -> Result<Vec<IncomingMessage>, String> {
        Ok(self.inbox.borrow().clone())
    }

    fn get_profile(&self, sender_id: &str) -> Result<SenderProfile, String> {
        Ok(self
            .profiles
            .borrow()
            .get(sender_id)
            .cloned()
            .unwrap_or_else(|| SenderProfile {
                id: sender_id.into(),
                username: format!("user{sender_id}"),
                account_age_days: Some(900),
                followers: Some(200),
                has_profile_image: Some(true),
                bio: Some("hello".into()),
                ..Default::default()
            }))
    }

    fn send_reply(&self, conversation_id: &str, text: &str) -> Result<String, String> {
        self.sent
            .borrow_mut()
            .push((conversation_id.to_string(), text.to_string()));
        Ok("new-event".into())
    }

    fn block_user(&self, user_id: &str) -> Result<(), String> {
        self.blocked.borrow_mut().push(user_id.to_string());
        Ok(())
    }
}

struct FixedDrafter(&'static str);

impl ReplyDrafter for FixedDrafter {
    fn draft(&self, _ctx: &DraftContext<'_>) -> Result<DraftedReply, String> {
        Ok(DraftedReply {
            text: self.0.into(),
            via: "ai".into(),
        })
    }
}

fn cfg(dry_run: bool) -> EngineConfig {
    EngineConfig {
        my_user_id: "me".into(),
        policy: Policy::default(),
        dry_run,
    }
}

fn run(x: &FakeX, store: &mut Store, cfg: EngineConfig, drafter: &dyn ReplyDrafter) -> CycleReport {
    Engine::new(x, drafter, store, cfg).run_cycle().unwrap()
}

#[test]
fn clean_stranger_gets_one_ai_reply_and_costs_are_logged() {
    let x = FakeX::with(vec![msg("e1", "u1", "Hi, I liked your post.")]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(&x, &mut store, cfg(false), &FixedDrafter("Thanks, glad you liked it!"));

    assert_eq!(r.received, 1);
    assert_eq!(r.replied, 1);
    assert_eq!(r.cost_micros, cost::READ_DM_EVENT + cost::READ_USER + cost::SEND_DM);
    let sent = x.sent.borrow();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].0, "conv-u1");
    assert_eq!(sent[0].1, "Thanks, glad you liked it!");
    assert_eq!(store.replies_sent_to("u1").unwrap(), 1);
    assert_eq!(store.total_cost_micros().unwrap(), 35_000);
}

#[test]
fn dry_run_drafts_but_sends_nothing_and_does_not_use_the_cap() {
    let x = FakeX::with(vec![
        msg("e1", "u1", "message one"),
        msg("e2", "u1", "message two"),
        msg("e3", "u1", "message three"),
        msg("e4", "u1", "message four"),
    ]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(&x, &mut store, cfg(true), &FixedDrafter("Draft reply"));

    assert!(x.sent.borrow().is_empty());
    assert_eq!(r.replied, 4);
    assert_eq!(r.held, 0);
    assert_eq!(store.replies_sent_to("u1").unwrap(), 0);
    // No send happened, so only the real read costs are billed.
    assert_eq!(r.cost_micros, 4 * cost::READ_DM_EVENT + cost::READ_USER);
}

struct FailSendX(FakeX);

impl XApi for FailSendX {
    fn poll_messages(&self) -> Result<Vec<IncomingMessage>, String> {
        self.0.poll_messages()
    }
    fn get_profile(&self, sender_id: &str) -> Result<SenderProfile, String> {
        self.0.get_profile(sender_id)
    }
    fn send_reply(&self, _conversation_id: &str, _text: &str) -> Result<String, String> {
        Err("rate limited".into())
    }
    fn block_user(&self, user_id: &str) -> Result<(), String> {
        self.0.block_user(user_id)
    }
}

#[test]
fn failed_send_holds_the_sender_and_does_not_bill_the_send() {
    let x = FailSendX(FakeX::with(vec![
        msg("e1", "u1", "hello"),
        msg("e2", "u2", "hello"),
    ]));
    let mut store = Store::open_in_memory().unwrap();
    let r = Engine::new(&x, &FixedDrafter("reply"), &mut store, cfg(false))
        .run_cycle()
        .unwrap();

    assert_eq!(r.replied, 0);
    assert_eq!(r.held, 2);
    assert_eq!(r.cost_micros, 2 * cost::READ_DM_EVENT + 2 * cost::READ_USER);
    assert_eq!(store.review_queue().unwrap().len(), 2);
}

#[test]
fn scam_sender_is_blocked_with_no_reply() {
    let x = FakeX::with(vec![msg(
        "e1",
        "bad1",
        "Guaranteed profit with our crypto bot! Send us your wallet address.",
    )]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(&x, &mut store, cfg(false), &FixedDrafter("hi"));

    assert!(x.sent.borrow().is_empty());
    assert_eq!(*x.blocked.borrow(), vec!["bad1".to_string()]);
    assert_eq!(r.blocked, 1);
    assert_eq!(r.replied, 0);
    assert!(store.is_blocked("bad1").unwrap());
    let msgs = store.messages_for("bad1").unwrap();
    assert_eq!(msgs[0].verdict, xguard::model::Verdict::Scam);
}

#[test]
fn fourth_message_from_a_stranger_is_held_for_review() {
    let x = FakeX::with(vec![
        msg("e1", "u1", "one"),
        msg("e2", "u1", "two"),
        msg("e3", "u1", "three"),
        msg("e4", "u1", "four"),
    ]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(&x, &mut store, cfg(false), &FixedDrafter("reply"));

    assert_eq!(r.replied, 3);
    assert_eq!(r.held, 1);
    assert_eq!(x.sent.borrow().len(), 3);
    let queue = store.review_queue().unwrap();
    assert_eq!(queue.len(), 1);
    assert_eq!(queue[0].sender_id, "u1");
}

#[test]
fn opt_out_gets_one_acknowledgement_and_no_more_replies() {
    let x = FakeX::with(vec![msg("e1", "u1", "Please stop messaging me")]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(&x, &mut store, cfg(false), &FixedDrafter("should not be used"));

    assert_eq!(r.opted_out, 1);
    assert!(store.is_opted_out("u1").unwrap());
    let sent = x.sent.borrow();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].1.contains("will not message you again"));

    // A later message does not get another reply.
    drop(sent);
    let x2 = FakeX::with(vec![msg("e2", "u1", "hello again")]);
    let mut store2 = Store::open_in_memory().unwrap();
    store2.mark_opt_out("u1").unwrap();
    let r2 = run(&x2, &mut store2, cfg(false), &FixedDrafter("reply"));
    assert!(x2.sent.borrow().is_empty());
    assert_eq!(r2.skipped, 1);
}

#[test]
fn own_messages_and_duplicates_are_skipped() {
    let x = FakeX::with(vec![
        msg("e0", "me", "my own message"),
        msg("e1", "u1", "hello"),
        msg("e1", "u1", "hello"),
    ]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(&x, &mut store, cfg(false), &FixedDrafter("reply"));

    assert_eq!(r.skipped, 2);
    assert_eq!(r.replied, 1);
    assert_eq!(x.sent.borrow().len(), 1);
}

#[test]
fn unsafe_ai_reply_is_replaced_by_a_rules_reply() {
    let x = FakeX::with(vec![msg("e1", "u1", "Hello there")]);
    let mut store = Store::open_in_memory().unwrap();
    let r = run(
        &x,
        &mut store,
        cfg(false),
        &FixedDrafter("Check out https://evil.example for details"),
    );

    assert_eq!(r.replied, 1);
    let sent = x.sent.borrow();
    assert_eq!(sent.len(), 1);
    assert!(!sent[0].1.contains("http"));
    assert!(sent[0].1.contains("Reply STOP"));
}
