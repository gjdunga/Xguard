//! Report pack export: evidence for a manual report in the X app.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::json;

use crate::store::Store;

#[derive(Debug)]
pub struct ReportPack {
    pub path: PathBuf,
    pub json_path: PathBuf,
    pub markdown: String,
}

/// Write a markdown and JSON report pack for one sender into `out_dir`.
pub fn export_report_pack(store: &Store, sender_id: &str, out_dir: &Path) -> Result<ReportPack, String> {
    let sender = store
        .sender(sender_id)
        .map_err(|e| format!("store error: {e}"))?
        .ok_or_else(|| format!("no sender with id {sender_id}"))?;
    let messages = store
        .messages_for(sender_id)
        .map_err(|e| format!("store error: {e}"))?;

    let reason = suggest_reason(&sender.signals, &messages);

    let mut md = String::new();
    md.push_str(&format!("# Report pack: @{} ({})\n\n", sender.username, sender.sender_id));
    md.push_str(&format!("- Verdict: {}\n", sender.verdict));
    md.push_str(&format!("- Score: {}\n", sender.score));
    md.push_str(&format!("- Signals: {}\n", if sender.signals.is_empty() { "none" } else { &sender.signals }));
    md.push_str(&format!("- Suggested X report reason: {reason}\n"));
    md.push_str(&format!("- Blocked by bot: {}\n", if sender.blocked { "yes" } else { "no" }));
    md.push_str(&format!("- Messages: {}\n\n", messages.len()));
    md.push_str("## How to report\n\n");
    md.push_str("1. Open the chat with this account in the X app.\n");
    md.push_str("2. Choose Report, then pick the reason above.\n");
    md.push_str("3. Select the messages listed below as evidence.\n");
    md.push_str("4. Send one report. Do not send duplicates.\n\n");
    md.push_str("## Messages to select\n\n");
    for (i, m) in messages.iter().enumerate() {
        md.push_str(&format!(
            "{}. event `{}` ({}) — {}\n",
            i + 1,
            m.event_id,
            m.created_at.as_deref().unwrap_or("time unknown"),
            m.text.replace('\n', " ")
        ));
    }

    let json_doc = json!({
        "sender": {
            "id": sender.sender_id,
            "username": sender.username,
            "verdict": sender.verdict,
            "score": sender.score,
            "signals": sender.signals,
            "blocked": sender.blocked,
        },
        "suggested_reason": reason,
        "messages": messages.iter().map(|m| json!({
            "event_id": m.event_id,
            "conversation_id": m.conversation_id,
            "created_at": m.created_at,
            "text": m.text,
            "verdict": match m.verdict { crate::model::Verdict::Scam => "Scam", _ => "Unknown" },
            "score": m.score,
            "signals": m.signals,
        })).collect::<Vec<_>>(),
    });

    fs::create_dir_all(out_dir).map_err(|e| format!("cannot create {}: {e}", out_dir.display()))?;
    let safe_name: String = sender
        .username
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .collect();
    let base = format!("report-{}-{}", if safe_name.is_empty() { "unknown" } else { &safe_name }, sender.sender_id);
    let path = out_dir.join(format!("{base}.md"));
    let json_path = out_dir.join(format!("{base}.json"));
    fs::write(&path, &md).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    fs::write(
        &json_path,
        serde_json::to_string_pretty(&json_doc).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("cannot write {}: {e}", json_path.display()))?;
    Ok(ReportPack {
        path,
        json_path,
        markdown: md,
    })
}

fn suggest_reason(signals: &str, messages: &[crate::store::StoredMessage]) -> &'static str {
    let all = format!(
        "{} {}",
        signals,
        messages.iter().map(|m| m.signals.as_str()).collect::<Vec<_>>().join(" ")
    )
    .to_lowercase();
    if all.contains("impersonates support") {
        "Impersonation"
    } else {
        "Spam"
    }
}
