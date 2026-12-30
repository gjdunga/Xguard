//! SQLite storage for messages, senders, replies and costs.

use std::path::Path;

use rusqlite::{Connection, params};

use crate::model::{IncomingMessage, Verdict};

const SCHEMA: &str = r#"
CREATE TABLE IF NOT EXISTS messages (
  event_id        TEXT PRIMARY KEY,
  conversation_id TEXT NOT NULL,
  sender_id       TEXT NOT NULL,
  sender_username TEXT NOT NULL,
  text            TEXT NOT NULL,
  created_at      TEXT,
  verdict         TEXT NOT NULL,
  score           INTEGER NOT NULL,
  signals         TEXT NOT NULL DEFAULT '',
  received_at     TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS senders (
  sender_id  TEXT PRIMARY KEY,
  username   TEXT NOT NULL DEFAULT '',
  opted_out  INTEGER NOT NULL DEFAULT 0,
  blocked    INTEGER NOT NULL DEFAULT 0,
  review     INTEGER NOT NULL DEFAULT 0,
  verdict    TEXT NOT NULL DEFAULT 'Unknown',
  score      INTEGER NOT NULL DEFAULT 0,
  signals    TEXT NOT NULL DEFAULT ''
);
CREATE TABLE IF NOT EXISTS allowlist (
  username TEXT PRIMARY KEY
);
CREATE TABLE IF NOT EXISTS replies (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  sender_id  TEXT NOT NULL,
  text       TEXT NOT NULL,
  via        TEXT NOT NULL,
  dry_run    INTEGER NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
CREATE TABLE IF NOT EXISTS costs (
  id         INTEGER PRIMARY KEY AUTOINCREMENT,
  item       TEXT NOT NULL,
  micros     INTEGER NOT NULL,
  created_at TEXT NOT NULL DEFAULT (datetime('now'))
);
"#;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredMessage {
    pub event_id: String,
    pub conversation_id: String,
    pub sender_id: String,
    pub sender_username: String,
    pub text: String,
    pub created_at: Option<String>,
    pub verdict: Verdict,
    pub score: i32,
    pub signals: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SenderRow {
    pub sender_id: String,
    pub username: String,
    pub opted_out: bool,
    pub blocked: bool,
    pub review: bool,
    pub verdict: String,
    pub score: i32,
    pub signals: String,
}

pub struct Store {
    conn: Connection,
}

impl Store {
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        let conn = Connection::open(path)?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::init(Connection::open_in_memory()?)
    }

    fn init(conn: Connection) -> rusqlite::Result<Self> {
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    /// Save a received message with its scoring. Returns false when the event was already stored.
    pub fn save_message(
        &mut self,
        msg: &IncomingMessage,
        verdict: Verdict,
        score: i32,
        signals: &[String],
    ) -> rusqlite::Result<bool> {
        let verdict_str = verdict_str(verdict);
        let joined = signals.join("; ");
        let tx = self.conn.transaction()?;
        let inserted = tx.execute(
            "INSERT OR IGNORE INTO messages
                (event_id, conversation_id, sender_id, sender_username, text, created_at, verdict, score, signals)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                msg.event_id,
                msg.conversation_id,
                msg.sender_id,
                msg.sender_username,
                msg.text,
                msg.created_at,
                verdict_str,
                score,
                joined
            ],
        )?;
        if inserted == 1 {
            tx.execute(
                "INSERT INTO senders (sender_id, username, verdict, score, signals)
                 VALUES (?1, ?2, ?3, ?4, ?5)
                 ON CONFLICT(sender_id) DO UPDATE SET
                   username = excluded.username,
                   verdict = excluded.verdict,
                   score = excluded.score,
                   signals = excluded.signals",
                params![msg.sender_id, msg.sender_username, verdict_str, score, joined],
            )?;
        }
        tx.commit()?;
        Ok(inserted == 1)
    }

    pub fn has_seen(&self, event_id: &str) -> rusqlite::Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM messages WHERE event_id = ?1",
            params![event_id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    pub fn add_allowlist(&self, username: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT OR IGNORE INTO allowlist (username) VALUES (?1)",
            params![username.to_lowercase()],
        )?;
        Ok(())
    }

    pub fn is_allowlisted(&self, username: &str) -> rusqlite::Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM allowlist WHERE username = ?1",
            params![username.to_lowercase()],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    pub fn mark_opt_out(&mut self, sender_id: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO senders (sender_id, opted_out) VALUES (?1, 1)
             ON CONFLICT(sender_id) DO UPDATE SET opted_out = 1",
            params![sender_id],
        )?;
        Ok(())
    }

    pub fn is_opted_out(&self, sender_id: &str) -> rusqlite::Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM senders WHERE sender_id = ?1 AND opted_out = 1",
            params![sender_id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    pub fn mark_review(&mut self, sender_id: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO senders (sender_id, review) VALUES (?1, 1)
             ON CONFLICT(sender_id) DO UPDATE SET review = 1",
            params![sender_id],
        )?;
        Ok(())
    }

    pub fn mark_blocked(&mut self, sender_id: &str) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO senders (sender_id, blocked) VALUES (?1, 1)
             ON CONFLICT(sender_id) DO UPDATE SET blocked = 1, review = 0",
            params![sender_id],
        )?;
        Ok(())
    }

    pub fn is_blocked(&self, sender_id: &str) -> rusqlite::Result<bool> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM senders WHERE sender_id = ?1 AND blocked = 1",
            params![sender_id],
            |r| r.get(0),
        )?;
        Ok(n > 0)
    }

    /// Count live (not dry-run) replies sent to a sender.
    pub fn replies_sent_to(&self, sender_id: &str) -> rusqlite::Result<u32> {
        let n: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM replies WHERE sender_id = ?1 AND dry_run = 0",
            params![sender_id],
            |r| r.get(0),
        )?;
        Ok(n as u32)
    }

    pub fn record_reply(
        &mut self,
        sender_id: &str,
        text: &str,
        via: &str,
        dry_run: bool,
    ) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO replies (sender_id, text, via, dry_run) VALUES (?1, ?2, ?3, ?4)",
            params![sender_id, text, via, i32::from(dry_run)],
        )?;
        Ok(())
    }

    pub fn add_cost(&mut self, item: &str, micros: i64) -> rusqlite::Result<()> {
        self.conn.execute(
            "INSERT INTO costs (item, micros) VALUES (?1, ?2)",
            params![item, micros],
        )?;
        Ok(())
    }

    pub fn total_cost_micros(&self) -> rusqlite::Result<i64> {
        let total: i64 =
            self.conn
                .query_row("SELECT COALESCE(SUM(micros), 0) FROM costs", [], |r| r.get(0))?;
        Ok(total)
    }

    pub fn messages_for(&self, sender_id: &str) -> rusqlite::Result<Vec<StoredMessage>> {
        let mut stmt = self.conn.prepare(
            "SELECT event_id, conversation_id, sender_id, sender_username, text, created_at,
                    verdict, score, signals
             FROM messages WHERE sender_id = ?1 ORDER BY rowid",
        )?;
        let rows = stmt.query_map(params![sender_id], |r| {
            let v: String = r.get(6)?;
            Ok(StoredMessage {
                event_id: r.get(0)?,
                conversation_id: r.get(1)?,
                sender_id: r.get(2)?,
                sender_username: r.get(3)?,
                text: r.get(4)?,
                created_at: r.get(5)?,
                verdict: if v == "Scam" {
                    Verdict::Scam
                } else {
                    Verdict::Unknown
                },
                score: r.get(7)?,
                signals: r.get(8)?,
            })
        })?;
        rows.collect()
    }

    pub fn sender(&self, sender_id: &str) -> rusqlite::Result<Option<SenderRow>> {
        let mut stmt = self.conn.prepare(
            "SELECT sender_id, username, opted_out, blocked, review, verdict, score, signals
             FROM senders WHERE sender_id = ?1",
        )?;
        let mut rows = stmt.query_map(params![sender_id], map_sender_row)?;
        rows.next().transpose()
    }

    pub fn review_queue(&self) -> rusqlite::Result<Vec<SenderRow>> {
        self.senders_where("SELECT sender_id, username, opted_out, blocked, review, verdict, score, signals
                            FROM senders WHERE review = 1 ORDER BY rowid")
    }

    pub fn blocked_senders(&self) -> rusqlite::Result<Vec<SenderRow>> {
        self.senders_where("SELECT sender_id, username, opted_out, blocked, review, verdict, score, signals
                            FROM senders WHERE blocked = 1 ORDER BY rowid")
    }

    pub fn allowlist(&self) -> rusqlite::Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT username FROM allowlist ORDER BY username")?;
        let rows = stmt.query_map([], |r| r.get(0))?;
        rows.collect()
    }

    fn senders_where(&self, sql: &str) -> rusqlite::Result<Vec<SenderRow>> {
        let mut stmt = self.conn.prepare(sql)?;
        let rows = stmt.query_map([], map_sender_row)?;
        rows.collect()
    }
}

fn map_sender_row(r: &rusqlite::Row<'_>) -> rusqlite::Result<SenderRow> {
    Ok(SenderRow {
        sender_id: r.get(0)?,
        username: r.get(1)?,
        opted_out: r.get::<_, i64>(2)? != 0,
        blocked: r.get::<_, i64>(3)? != 0,
        review: r.get::<_, i64>(4)? != 0,
        verdict: r.get(5)?,
        score: r.get(6)?,
        signals: r.get(7)?,
    })
}

pub fn verdict_str(v: Verdict) -> &'static str {
    match v {
        Verdict::Unknown => "Unknown",
        Verdict::Scam => "Scam",
    }
}
