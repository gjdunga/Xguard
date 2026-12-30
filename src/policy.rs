//! Reply policy: turns a scorer result into one action.

use crate::model::{Scoring, Verdict};

/// Limits for automatic replies.
#[derive(Debug, Clone)]
pub struct Policy {
    /// Max auto replies to an unknown sender before a human must review.
    pub max_auto_replies_per_stranger: u32,
    /// Max auto replies to an allowlisted sender.
    pub max_auto_replies_per_trusted: u32,
}

impl Default for Policy {
    fn default() -> Self {
        Self {
            max_auto_replies_per_stranger: 3,
            max_auto_replies_per_trusted: 20,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Decision {
    /// Send a drafted reply.
    Reply,
    /// Do not reply. Put the chat in the human review queue.
    HoldForReview,
    /// Do not reply. Block the sender and keep the proof.
    BlockAndIgnore,
    /// Sender asked us to stop. Record the opt-out and reply once to confirm.
    OptOut,
}

/// Decide what to do with one incoming message.
pub fn decide(allowlisted: bool, scoring: &Scoring, replies_so_far: u32, policy: &Policy) -> Decision {
    if scoring.verdict == Verdict::Scam {
        return Decision::BlockAndIgnore;
    }
    let cap = if allowlisted {
        policy.max_auto_replies_per_trusted
    } else {
        policy.max_auto_replies_per_stranger
    };
    if replies_so_far < cap {
        Decision::Reply
    } else {
        Decision::HoldForReview
    }
}

/// True when the message asks us to stop messaging.
pub fn is_opt_out(text: &str) -> bool {
    let lower = text.to_lowercase();
    let compact = lower.trim().trim_matches(|c: char| !c.is_alphanumeric());
    if compact == "stop" || compact == "unsubscribe" {
        return true;
    }
    const PHRASES: &[&str] = &[
        "stop messaging",
        "stop contacting",
        "opt out",
        "opt-out",
        "unsubscribe",
        "leave me alone",
        "do not message",
        "don't message",
    ];
    if PHRASES.iter().any(|p| lower.contains(p)) {
        return true;
    }
    // "stop" as its own word, but not inside "stopwatch" or "stop by".
    lower
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| w == "stop")
        && !lower.contains("stop by")
}
