use xguard::model::{Scoring, Verdict};
use xguard::policy::{Decision, Policy, decide, is_opt_out};

fn unknown() -> Scoring {
    Scoring { verdict: Verdict::Unknown, score: 1, signals: vec![] }
}

fn scam() -> Scoring {
    Scoring { verdict: Verdict::Scam, score: 7, signals: vec!["crypto or investment pitch (+3)".into()] }
}

#[test]
fn stranger_with_clean_message_gets_a_reply() {
    let p = Policy::default();
    assert_eq!(decide(false, &unknown(), 0, &p), Decision::Reply);
}

#[test]
fn stranger_is_capped_and_then_held_for_review() {
    let p = Policy::default();
    assert_eq!(decide(false, &unknown(), 2, &p), Decision::Reply);
    assert_eq!(decide(false, &unknown(), 3, &p), Decision::HoldForReview);
}

#[test]
fn clear_scam_is_blocked_and_not_answered() {
    let p = Policy::default();
    assert_eq!(decide(false, &scam(), 0, &p), Decision::BlockAndIgnore);
    assert_eq!(decide(true, &scam(), 0, &p), Decision::BlockAndIgnore);
}

#[test]
fn allowlisted_sender_gets_more_replies_than_a_stranger() {
    let p = Policy::default();
    assert_eq!(decide(true, &unknown(), 5, &p), Decision::Reply);
    assert_eq!(decide(true, &unknown(), 20, &p), Decision::HoldForReview);
}

#[test]
fn opt_out_words_are_recognized() {
    assert!(is_opt_out("STOP"));
    assert!(is_opt_out("Please stop messaging me."));
    assert!(is_opt_out("unsubscribe"));
    assert!(is_opt_out("I want to opt out"));
    assert!(!is_opt_out("I will stop by the shop later"));
    assert!(!is_opt_out("Here is a photo of my stopwatch"));
}
