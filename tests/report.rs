use xguard::model::{IncomingMessage, Verdict};
use xguard::report::export_report_pack;
use xguard::store::Store;

fn tmp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("xguard-test-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn report_pack_lists_messages_and_suggests_a_reason() {
    let mut store = Store::open_in_memory().unwrap();
    let m1 = IncomingMessage {
        event_id: "ev-1".into(),
        conversation_id: "conv-9".into(),
        sender_id: "u9".into(),
        sender_username: "scammer".into(),
        text: "This is X support team. Send us the verification code.".into(),
        created_at: Some("2026-12-30T10:00:00Z".into()),
    };
    let m2 = IncomingMessage {
        event_id: "ev-2".into(),
        conversation_id: "conv-9".into(),
        sender_id: "u9".into(),
        sender_username: "scammer".into(),
        text: "Verify your account now or it will be closed.".into(),
        created_at: Some("2026-12-30T10:01:00Z".into()),
    };
    store
        .save_message(&m1, Verdict::Scam, 8, &["impersonates support (+3)".into()])
        .unwrap();
    store
        .save_message(&m2, Verdict::Scam, 6, &["impersonates support (+3)".into()])
        .unwrap();
    store.mark_blocked("u9").unwrap();

    let out = tmp_dir("report");
    let pack = export_report_pack(&store, "u9", &out).unwrap();

    assert!(pack.path.exists());
    assert!(pack.json_path.exists());
    let md = std::fs::read_to_string(&pack.path).unwrap();
    assert!(md.contains("@scammer"));
    assert!(md.contains("Impersonation"));
    assert!(md.contains("ev-1"));
    assert!(md.contains("ev-2"));
    assert!(md.contains("verification code"));
    let js: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&pack.json_path).unwrap()).unwrap();
    assert_eq!(js["sender"]["id"], "u9");
    assert_eq!(js["messages"].as_array().unwrap().len(), 2);
}

#[test]
fn report_pack_for_unknown_sender_fails_cleanly() {
    let store = Store::open_in_memory().unwrap();
    let out = tmp_dir("report-missing");
    let err = export_report_pack(&store, "nope", &out).unwrap_err();
    assert!(err.contains("no sender"));
}
