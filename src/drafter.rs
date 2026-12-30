//! Reply drafting: semi-canned rules, plus the Freebuff Developer API (OpenAI-compatible).

use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct DraftContext<'a> {
    pub sender: &'a str,
    pub message: &'a str,
    /// Earlier messages in this conversation, oldest first.
    pub history: &'a [String],
    /// True when this is the first reply we send to this sender.
    pub first_reply: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DraftedReply {
    pub text: String,
    /// "rules" or "ai".
    pub via: String,
}

pub trait ReplyDrafter {
    fn draft(&self, ctx: &DraftContext<'_>) -> Result<DraftedReply, String>;
}

/// Semi-canned replies chosen by simple keyword rules.
#[derive(Debug, Clone)]
pub struct RulesTemplates {
    pub greeting: String,
    pub question: String,
    pub thanks: String,
    pub default: String,
    pub opt_out_ack: String,
    pub opt_out_note: String,
}

impl Default for RulesTemplates {
    fn default() -> Self {
        Self {
            greeting: "Hi, thanks for the message. What can I help you with?".into(),
            question: "Thanks for asking. I will look at this and get back to you.".into(),
            thanks: "You are welcome. Thanks for reaching out.".into(),
            default: "Thanks for your message. I read every note.".into(),
            opt_out_ack: "Understood. I will not message you again.".into(),
            opt_out_note: " Reply STOP if you do not want more messages.".into(),
        }
    }
}

pub struct RulesDrafter {
    pub templates: RulesTemplates,
}

impl Default for RulesDrafter {
    fn default() -> Self {
        Self {
            templates: RulesTemplates::default(),
        }
    }
}

impl RulesDrafter {
    fn pick<'a>(&'a self, message: &str) -> &'a str {
        let lower = message.to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));
        if has(&["thank", "thanks", "thx", "appreciate"]) {
            &self.templates.thanks
        } else if has(&["hello", "hey", "hi ", "hi!", "hi,"]) || lower.trim() == "hi" {
            &self.templates.greeting
        } else if lower.contains('?')
            || has(&["how ", "what ", "when ", "where ", "why ", "can you", "could you"])
        {
            &self.templates.question
        } else {
            &self.templates.default
        }
    }
}

impl ReplyDrafter for RulesDrafter {
    fn draft(&self, ctx: &DraftContext<'_>) -> Result<DraftedReply, String> {
        let mut text = self.pick(ctx.message).to_string();
        if ctx.first_reply {
            text.push_str(&self.templates.opt_out_note);
        }
        Ok(DraftedReply {
            text,
            via: "rules".into(),
        })
    }
}

/// Transport boundary so the Freebuff call can be tested without the network.
pub trait Transport {
    fn post(&self, url: &str, bearer: &str, body: &Value) -> Result<Value, String>;
}

/// Real HTTPS transport.
pub struct UreqTransport;

impl Transport for UreqTransport {
    fn post(&self, url: &str, bearer: &str, body: &Value) -> Result<Value, String> {
        let response = ureq::post(url)
            .header("Authorization", &format!("Bearer {bearer}"))
            .header("Content-Type", "application/json")
            .send_json(body.clone())
            .map_err(|e| format!("freebuff request failed: {e}"))?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| format!("freebuff read failed: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("freebuff bad JSON: {e}"))
    }
}

#[derive(Debug, Clone)]
pub struct FreebuffConfig {
    /// Example: https://freebuff.com/api/v1/paid
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

pub struct FreebuffDrafter {
    cfg: FreebuffConfig,
    transport: Box<dyn Transport>,
}

pub const SYSTEM_PROMPT: &str = "You write short replies to direct messages on X. \
Rules: use plain, friendly English. One or two short sentences. \
Never include links, email addresses or phone numbers. \
Never promise money, prizes, verification or account help. \
Never ask for passwords, codes, money or personal data. \
Do not claim to be X support. \
When the sender asks to stop, reply only: Understood. I will not message you again. \
On a first reply to a stranger, end with: Reply STOP if you do not want more messages.";

impl FreebuffDrafter {
    pub fn new(cfg: FreebuffConfig, transport: Box<dyn Transport>) -> Self {
        Self { cfg, transport }
    }

    pub fn build_request(&self, ctx: &DraftContext<'_>) -> Value {
        let mut user = String::new();
        user.push_str(&format!("Sender: @{}\n", ctx.sender));
        if !ctx.history.is_empty() {
            user.push_str("Earlier messages in this chat:\n");
            for line in ctx.history {
                user.push_str(&format!("- {line}\n"));
            }
        }
        user.push_str(&format!(
            "New message to answer{}:\n{}\n\nWrite one reply.",
            if ctx.first_reply {
                " (first reply to this sender)"
            } else {
                ""
            },
            ctx.message
        ));
        json!({
            "model": self.cfg.model,
            "messages": [
                { "role": "system", "content": SYSTEM_PROMPT },
                { "role": "user", "content": user }
            ],
            "max_tokens": 120,
            "stream": false
        })
    }
}

impl ReplyDrafter for FreebuffDrafter {
    fn draft(&self, ctx: &DraftContext<'_>) -> Result<DraftedReply, String> {
        let url = format!("{}/chat/completions", self.cfg.base_url.trim_end_matches('/'));
        let body = self.build_request(ctx);
        let response = self.transport.post(&url, &self.cfg.api_key, &body)?;
        let text = response
            .pointer("/choices/0/message/content")
            .and_then(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "freebuff response had no message content".to_string())?;
        Ok(DraftedReply {
            text: text.to_string(),
            via: "ai".into(),
        })
    }
}

/// Uses the AI when configured and working, otherwise the rules drafter.
pub struct CompositeDrafter {
    pub ai: Option<FreebuffDrafter>,
    pub fallback: RulesDrafter,
}

impl CompositeDrafter {
    pub fn new(ai: Option<FreebuffDrafter>) -> Self {
        Self {
            ai,
            fallback: RulesDrafter::default(),
        }
    }
}

impl ReplyDrafter for CompositeDrafter {
    fn draft(&self, ctx: &DraftContext<'_>) -> Result<DraftedReply, String> {
        if let Some(ai) = &self.ai {
            if let Ok(reply) = ai.draft(ctx) {
                return Ok(reply);
            }
            eprintln!("warning: AI draft failed, using rules reply");
        }
        self.fallback.draft(ctx)
    }
}
