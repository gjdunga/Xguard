use xguard::xapi::{parse_dm_events, parse_profile, parse_ymd};

#[test]
fn parses_dm_events_with_usernames() {
    let json = serde_json::json!({
        "data": [
            {"id": "e1", "text": "hello", "sender_id": "42", "conversation_id": "c1", "created_at": "2026-01-01T00:00:00.000Z"},
            {"id": "e2", "event_type": "TypingStart", "sender_id": "42", "conversation_id": "c1"}
        ],
        "includes": {"users": [{"id": "42", "username": "alice"}]}
    });
    let msgs = parse_dm_events(&json);
    assert_eq!(msgs.len(), 1);
    assert_eq!(msgs[0].event_id, "e1");
    assert_eq!(msgs[0].sender_username, "alice");
    assert_eq!(msgs[0].conversation_id, "c1");
}

#[test]
fn parses_profile_and_account_age() {
    let json = serde_json::json!({
        "data": {
            "id": "42",
            "username": "alice",
            "created_at": "2020-01-01T00:00:00.000Z",
            "description": "hi",
            "profile_image_url": "https://pbs.twimg.com/default_profile_normal.png",
            "verified": false,
            "public_metrics": {"followers_count": 3, "following_count": 10}
        }
    });
    let p = parse_profile(&json).unwrap();
    assert_eq!(p.username, "alice");
    assert_eq!(p.followers, Some(3));
    assert_eq!(p.has_profile_image, Some(false));
    assert!(p.account_age_days.unwrap() > 365);
}

#[test]
fn ymd_and_missing_profile() {
    assert_eq!(parse_ymd("1970-01-01T00:00:00Z"), Some(0));
    assert_eq!(parse_ymd("2020-01-01"), Some(18262));
    assert_eq!(parse_ymd("bad"), None);
    assert!(parse_profile(&serde_json::json!({"errors": []})).is_none());
}
