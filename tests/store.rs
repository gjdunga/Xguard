use xguard::cost;
use xguard::model::{IncomingMessage, Verdict};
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

#[test]
fn message_is_saved_once_and_duplicates_are_rejected() {
    let mut s = Store::open_in_memory().unwrap();
    let m = msg("e1", "u1", "hello");
    assert!(s.save_message(&m, Verdict::Unknown, 0, &[]).unwrap());
    assert!(!s.save_message(&m, Verdict::Unknown, 0, &[]).unwrap());
    assert!(s.has_seen("e1").unwrap());
    let list = s.messages_for("u1").unwrap();
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].text, "hello");
}

#[test]
fn scam_verdict_is_kept_with_signals() {
    let mut s = Store::open_in_memory().unwrap();
    let m = msg("e2", "u2", "crypto pitch");
    s.save_message(&m, Verdict::Scam, 8, &["crypto or investment pitch (+3)".into()])
        .unwrap();
    let list = s.messages_for("u2").unwrap();
    assert_eq!(list[0].verdict, Verdict::Scam);
    assert_eq!(list[0].score, 8);
    assert!(list[0].signals.contains("crypto"));
    let sender = s.sender("u2").unwrap().unwrap();
    assert_eq!(sender.verdict, "Scam");
}

#[test]
fn allowlist_matches_username_case_insensitively() {
    let s = Store::open_in_memory().unwrap();
    s.add_allowlist("Alice").unwrap();
    assert!(s.is_allowlisted("alice").unwrap());
    assert!(!s.is_allowlisted("bob").unwrap());
}

#[test]
fn only_live_replies_count_toward_the_cap() {
    let mut s = Store::open_in_memory().unwrap();
    s.record_reply("u1", "hi", "rules", true).unwrap();
    s.record_reply("u1", "hi", "ai", false).unwrap();
    s.record_reply("u1", "hi again", "ai", false).unwrap();
    assert_eq!(s.replies_sent_to("u1").unwrap(), 2);
}

#[test]
fn opt_out_and_block_flags_are_stored() {
    let mut s = Store::open_in_memory().unwrap();
    s.mark_opt_out("u1").unwrap();
    assert!(s.is_opted_out("u1").unwrap());
    assert!(!s.is_opted_out("u2").unwrap());
    s.mark_blocked("u2").unwrap();
    assert!(s.is_blocked("u2").unwrap());
    assert!(!s.is_blocked("u1").unwrap());
}

#[test]
fn costs_are_summed_in_micro_dollars() {
    let mut s = Store::open_in_memory().unwrap();
    s.add_cost("send", cost::SEND_DM).unwrap();
    s.add_cost("read", cost::READ_DM_EVENT).unwrap();
    assert_eq!(s.total_cost_micros().unwrap(), 25_000);
    assert_eq!(cost::format_usd(25_000), "$0.03");
}
