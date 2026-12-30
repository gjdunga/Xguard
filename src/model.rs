//! Core data types shared across the crate.

/// Public profile details for a DM sender.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SenderProfile {
    pub id: String,
    pub username: String,
    /// Account age in days, when known.
    pub account_age_days: Option<u32>,
    pub followers: Option<u64>,
    pub following: Option<u64>,
    pub has_profile_image: Option<bool>,
    pub bio: Option<String>,
    pub verified: bool,
}

/// One received direct message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingMessage {
    pub event_id: String,
    pub conversation_id: String,
    pub sender_id: String,
    pub sender_username: String,
    pub text: String,
    pub created_at: Option<String>,
}

/// What the rules think of a sender and their message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verdict {
    Unknown,
    Scam,
}

/// Result of the rules classifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Scoring {
    pub verdict: Verdict,
    pub score: i32,
    pub signals: Vec<String>,
}
