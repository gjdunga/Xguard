use xguard::model::{SenderProfile, Verdict};
use xguard::rules::classify;

fn old_clean() -> SenderProfile {
    SenderProfile {
        id: "1".into(),
        username: "alice".into(),
        account_age_days: Some(1500),
        followers: Some(420),
        following: Some(300),
        has_profile_image: Some(true),
        bio: Some("Gardener and coffee fan.".into()),
        verified: false,
    }
}

#[test]
fn friendly_message_from_established_account_is_unknown() {
    let s = classify(&old_clean(), "Hi! I liked your post about the garden.");
    assert_eq!(s.verdict, Verdict::Unknown);
    assert!(s.score < 5, "score was {}", s.score);
}

#[test]
fn crypto_pitch_from_new_account_is_scam() {
    let p = SenderProfile {
        account_age_days: Some(3),
        followers: Some(2),
        following: Some(800),
        has_profile_image: Some(false),
        bio: Some(String::new()),
        ..Default::default()
    };
    let s = classify(&p, "Guaranteed profit with our crypto trading bot. Join t.me/xyz now!");
    assert_eq!(s.verdict, Verdict::Scam);
    assert!(s.signals.iter().any(|x| x.contains("crypto")));
    assert!(s.signals.iter().any(|x| x.contains("new account")));
}

#[test]
fn support_impersonation_asking_for_code_is_scam() {
    let s = classify(
        &old_clean(),
        "Hello, this is X support team. Verify your account: send us the verification code.",
    );
    assert_eq!(s.verdict, Verdict::Scam);
}

#[test]
fn gift_card_request_is_scam() {
    let s = classify(&old_clean(), "I can help you, but please buy a gift card first.");
    assert_eq!(s.verdict, Verdict::Scam);
}

#[test]
fn verified_account_pitch_scores_lower_than_unverified() {
    let unverified = classify(&old_clean(), "Check out this crypto investment opportunity.");
    let mut p = old_clean();
    p.verified = true;
    let verified = classify(&p, "Check out this crypto investment opportunity.");
    assert!(verified.score < unverified.score);
}

#[test]
fn single_weak_signal_is_not_scam() {
    let s = classify(&old_clean(), "Can you send me a link to the article?");
    assert_eq!(s.verdict, Verdict::Unknown);
}
