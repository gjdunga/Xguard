//! Real X API v2 client over HTTPS (ureq), plus pure JSON parsing helpers.

use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::Value;

use crate::engine::XApi;
use crate::model::{IncomingMessage, SenderProfile};

pub const API_BASE: &str = "https://api.x.com/2";

pub struct HttpXApi {
    pub base_url: String,
    pub bearer: String,
    pub my_user_id: String,
}

impl HttpXApi {
    pub fn new(bearer: impl Into<String>, my_user_id: impl Into<String>) -> Self {
        Self {
            base_url: API_BASE.into(),
            bearer: bearer.into(),
            my_user_id: my_user_id.into(),
        }
    }

    fn get(&self, path: &str) -> Result<Value, String> {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), path);
        let response = ureq::get(&url)
            .header("Authorization", &format!("Bearer {}", self.bearer))
            .call()
            .map_err(|e| format!("X GET {path} failed: {e}"))?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| format!("X GET {path} read failed: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("X GET {path} bad JSON: {e}"))
    }

    fn post(&self, path: &str, body: &Value) -> Result<Value, String> {
        let url = format!("{}{}", self.base_url.trim_end_matches('/'), path);
        let response = ureq::post(&url)
            .header("Authorization", &format!("Bearer {}", self.bearer))
            .header("Content-Type", "application/json")
            .send_json(body.clone())
            .map_err(|e| format!("X POST {path} failed: {e}"))?;
        let text = response
            .into_body()
            .read_to_string()
            .map_err(|e| format!("X POST {path} read failed: {e}"))?;
        if text.trim().is_empty() {
            return Ok(Value::Null);
        }
        serde_json::from_str(&text).map_err(|e| format!("X POST {path} bad JSON: {e}"))
    }
}

impl XApi for HttpXApi {
    fn poll_messages(&self) -> Result<Vec<IncomingMessage>, String> {
        let path = "/dm_events?event_types=MessageCreate&max_results=25\
                    &dm_event.fields=id,text,created_at,sender_id,conversation_id\
                    &expansions=sender_id&user.fields=username";
        let json = self.get(path)?;
        Ok(parse_dm_events(&json))
    }

    fn get_profile(&self, sender_id: &str) -> Result<SenderProfile, String> {
        let path = format!(
            "/users/{sender_id}?user.fields=created_at,public_metrics,profile_image_url,description,verified"
        );
        let json = self.get(&path)?;
        parse_profile(&json).ok_or_else(|| format!("profile for {sender_id} was not in the response"))
    }

    fn send_reply(&self, conversation_id: &str, text: &str) -> Result<String, String> {
        let path = format!("/dm_conversations/{conversation_id}/messages");
        let json = self.post(&path, &serde_json::json!({ "text": text }))?;
        Ok(json
            .pointer("/data/id")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string())
    }

    fn block_user(&self, user_id: &str) -> Result<(), String> {
        let path = format!("/users/{}/blocking/{user_id}", self.my_user_id);
        self.post(&path, &serde_json::json!({}))?;
        Ok(())
    }
}

/// Parse a `/2/dm_events` response into messages. Unknown shapes are skipped.
pub fn parse_dm_events(json: &Value) -> Vec<IncomingMessage> {
    let mut usernames: std::collections::HashMap<&str, &str> = std::collections::HashMap::new();
    if let Some(users) = json.pointer("/includes/users").and_then(|v| v.as_array()) {
        for user in users {
            if let (Some(id), Some(name)) = (
                user.get("id").and_then(|v| v.as_str()),
                user.get("username").and_then(|v| v.as_str()),
            ) {
                usernames.insert(id, name);
            }
        }
    }
    let mut out = Vec::new();
    let Some(events) = json.get("data").and_then(|v| v.as_array()) else {
        return out;
    };
    for ev in events {
        let Some(id) = ev.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(sender_id) = ev.get("sender_id").and_then(|v| v.as_str()) else {
            continue;
        };
        let text = ev.get("text").and_then(|v| v.as_str()).unwrap_or("");
        // Skip event types other than MessageCreate (for example typing indicators).
        if ev.get("event_type").and_then(|v| v.as_str()).is_some_and(|t| t != "MessageCreate") {
            continue;
        }
        out.push(IncomingMessage {
            event_id: id.to_string(),
            conversation_id: ev
                .get("conversation_id")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string(),
            sender_id: sender_id.to_string(),
            sender_username: usernames
                .get(sender_id)
                .copied()
                .unwrap_or("unknown")
                .to_string(),
            text: text.to_string(),
            created_at: ev.get("created_at").and_then(|v| v.as_str()).map(str::to_string),
        });
    }
    out
}

/// Parse a `/2/users/:id` response. Returns `None` when `data` is missing.
pub fn parse_profile(json: &Value) -> Option<SenderProfile> {
    let data = json.get("data")?;
    let id = data.get("id").and_then(|v| v.as_str()).unwrap_or("").to_string();
    let username = data
        .get("username")
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let created_at = data.get("created_at").and_then(|v| v.as_str());
    let account_age_days = created_at
        .and_then(parse_ymd)
        .map(|days| days_since_epoch_now().saturating_sub(days) as u32);
    let metrics = data.get("public_metrics");
    let followers = metrics.and_then(|m| m.get("followers_count")).and_then(|v| v.as_u64());
    let following = metrics.and_then(|m| m.get("following_count")).and_then(|v| v.as_u64());
    let image = data
        .get("profile_image_url")
        .and_then(|v| v.as_str())
        .unwrap_or("");
    let has_profile_image = Some(image.starts_with("http") && !image.contains("default_profile"));
    let bio = data
        .get("description")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let verified = data.get("verified").and_then(|v| v.as_bool()).unwrap_or(false);
    Some(SenderProfile {
        id,
        username,
        account_age_days,
        followers,
        following,
        has_profile_image,
        bio,
        verified,
    })
}

/// Parse the date part of an ISO-8601 timestamp ("YYYY-MM-DD...") to days since 1970-01-01.
pub fn parse_ymd(s: &str) -> Option<i64> {
    let date = s.get(0..10)?;
    let mut parts = date.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(days_from_civil(y, m, d))
}

/// Howard Hinnant's days_from_civil.
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn days_since_epoch_now() -> i64 {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    secs / 86_400
}
