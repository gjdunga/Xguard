//! Rule-based scam scoring. No network, no database.
use crate::model::{Scoring, SenderProfile, Verdict};

/// Score at or above this value is treated as a scam.
pub const SCAM_THRESHOLD: i32 = 5;

pub fn classify(profile: &SenderProfile, text: &str) -> Scoring {
    let mut score = 0;
    let mut signals = Vec::new();
    let mut add = |pts: i32, why: &str| {
        score += pts;
        signals.push(format!("{why} ({pts:+})"));
    };

    let lower = text.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|w| lower.contains(w));

    if has(&[
        "crypto", "bitcoin", "ethereum", "usdt", "forex", "trading bot", "guaranteed",
        "investment", "airdrop", "pump",
    ]) {
        add(3, "crypto or investment pitch");
    }
    if has(&[
        "recover your account", "account suspended", "verify your account", "x support",
        "support team", "security team", "compliance team", "account recovery",
    ]) {
        add(3, "impersonates support");
    }
    if has(&[
        "seed phrase", "private key", "password", "2fa", "verification code", "gift card",
        "send money", "bank details", "wallet address", "claim your",
    ]) {
        add(5, "asks for money or credentials");
    }
    if has(&["telegram", "whatsapp", "t.me/", "wa.me/"]) {
        add(2, "moves chat off X");
    }
    if has(&["http://", "https://", "bit.ly", "tinyurl", "cutt.ly"]) {
        add(1, "contains a link");
    }
    if has(&["urgent", "act now", "last chance", "expires today", "right now"]) {
        add(1, "uses urgency");
    }

    if let Some(age) = profile.account_age_days {
        if age < 30 {
            add(2, "new account");
        }
    }
    if let Some(followers) = profile.followers {
        if followers < 10 {
            add(1, "few followers");
        }
    }
    if profile.has_profile_image == Some(false) {
        add(1, "no profile image");
    }
    if profile
        .bio
        .as_deref()
        .is_some_and(|b| b.trim().is_empty())
    {
        add(1, "empty bio");
    }
    if profile.verified {
        add(-2, "verified");
    }

    let verdict = if score >= SCAM_THRESHOLD {
        Verdict::Scam
    } else {
        Verdict::Unknown
    };
    Scoring {
        verdict,
        score,
        signals,
    }
}
