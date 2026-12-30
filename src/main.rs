//! xguard command line: poll X DMs, reply or block, and export report packs.

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;

use xguard::cost;
use xguard::drafter::{CompositeDrafter, DraftContext, FreebuffConfig, FreebuffDrafter, ReplyDrafter, UreqTransport};
use xguard::engine::{Engine, EngineConfig};
use xguard::policy::Policy;
use xguard::report::export_report_pack;
use xguard::store::Store;
use xguard::xapi::HttpXApi;

const DEFAULT_BASE_URL: &str = "https://freebuff.com/api/v1/paid";
const DEFAULT_MODEL: &str = "gpt-4o-mini";

fn env_or(name: &str, default: &str) -> String {
    env::var(name)
        .ok()
        .filter(|v| !v.trim().is_empty())
        .unwrap_or_else(|| default.to_string())
}

fn db_path() -> PathBuf {
    PathBuf::from(env_or("XGUARD_DB", "xguard.db"))
}

fn build_drafter() -> CompositeDrafter {
    let ai = env::var("FREEBUFF_API_KEY").ok().filter(|v| !v.trim().is_empty()).map(|key| {
        FreebuffDrafter::new(
            FreebuffConfig {
                base_url: env_or("FREEBUFF_BASE_URL", DEFAULT_BASE_URL),
                api_key: key,
                model: env_or("FREEBUFF_MODEL", DEFAULT_MODEL),
            },
            Box::new(UreqTransport),
        )
    });
    CompositeDrafter::new(ai)
}

fn usage() {
    eprintln!(
        "xguard - X DM guard for scammers\n\
         \n\
         Commands:\n\
         \x20 run [--dry-run] [--once] [--interval SECS]   Poll X DMs and act (default interval 60s)\n\
         \x20 draft <text>                                 Print a draft reply (rules or Freebuff AI)\n\
         \x20 allow <username>                             Never block or cap this sender\n\
         \x20 allowlist                                    List allowlisted usernames\n\
         \x20 review                                       List senders held for review\n\
         \x20 blocked                                      List blocked senders\n\
         \x20 cost                                         Show total X API cost so far\n\
         \x20 report <sender_id> [--out DIR]              Export a report pack (default: reports)\n\
         \n\
         Environment:\n\
         \x20 X_USER_ACCESS_TOKEN   X OAuth 2.0 user access token (dm.read, dm.write, tweet.read, users.read, block.write)\n\
         \x20 X_USER_ID            Your numeric X user ID (required for block)\n\
         \x20 FREEBUFF_API_KEY     Freebuff Developer API key (optional; rules replies are used when unset)\n\
         \x20 FREEBUFF_MODEL       Default {DEFAULT_MODEL}\n\
         \x20 FREEBUFF_BASE_URL    Default {DEFAULT_BASE_URL}\n\
         \x20 XGUARD_DB            Default xguard.db"
    );
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        usage();
        return ExitCode::from(2);
    };
    match run(cmd, &args[1..]) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::FAILURE
        }
    }
}

fn run(cmd: &str, rest: &[String]) -> Result<(), String> {
    match cmd {
        "allow" => {
            let name = rest.first().ok_or("usage: xguard allow <username>")?;
            let name = name.trim_start_matches('@');
            if name.is_empty() {
                return Err("username is empty".into());
            }
            let store = Store::open(&db_path()).map_err(|e| e.to_string())?;
            store.add_allowlist(name).map_err(|e| e.to_string())?;
            println!("Added @{name} to the allowlist.");
            Ok(())
        }
        "allowlist" => {
            let store = Store::open(&db_path()).map_err(|e| e.to_string())?;
            let list = store.allowlist().map_err(|e| e.to_string())?;
            if list.is_empty() {
                println!("Allowlist is empty.");
            }
            for name in list {
                println!("@{name}");
            }
            Ok(())
        }
        "review" => {
            let store = Store::open(&db_path()).map_err(|e| e.to_string())?;
            let rows = store.review_queue().map_err(|e| e.to_string())?;
            if rows.is_empty() {
                println!("No senders held for review.");
            }
            for r in rows {
                println!("{} @{} score={} signals={}", r.sender_id, r.username, r.score, r.signals);
            }
            Ok(())
        }
        "blocked" => {
            let store = Store::open(&db_path()).map_err(|e| e.to_string())?;
            let rows = store.blocked_senders().map_err(|e| e.to_string())?;
            if rows.is_empty() {
                println!("No blocked senders.");
            }
            for r in rows {
                println!("{} @{} score={} signals={}", r.sender_id, r.username, r.score, r.signals);
            }
            Ok(())
        }
        "cost" => {
            let store = Store::open(&db_path()).map_err(|e| e.to_string())?;
            let micros = store.total_cost_micros().map_err(|e| e.to_string())?;
            println!("Total X API cost: {}", cost::format_usd(micros));
            Ok(())
        }
        "report" => {
            let sender_id = rest.first().ok_or("usage: xguard report <sender_id> [--out DIR]")?;
            let mut out = PathBuf::from("reports");
            let mut i = 1;
            while i < rest.len() {
                if rest[i] == "--out" {
                    out = PathBuf::from(rest.get(i + 1).ok_or("--out needs a directory")?);
                    i += 2;
                } else {
                    i += 1;
                }
            }
            let store = Store::open(&db_path()).map_err(|e| e.to_string())?;
            let pack = export_report_pack(&store, sender_id, &out)?;
            println!("Wrote {}", pack.path.display());
            println!("Wrote {}", pack.json_path.display());
            println!("Open X, report the account, and attach these files.");
            Ok(())
        }
        "draft" => {
            let text = rest.join(" ");
            if text.trim().is_empty() {
                return Err("usage: xguard draft <text>".into());
            }
            let drafter = build_drafter();
            let ctx = DraftContext {
                sender: "stranger",
                message: &text,
                history: &[],
                first_reply: true,
            };
            let reply = drafter.draft(&ctx)?;
            println!("[{}] {}", reply.via, reply.text);
            Ok(())
        }
        "run" => run_loop(rest),
        _ => {
            usage();
            Err(format!("unknown command: {cmd}"))
        }
    }
}

fn run_loop(rest: &[String]) -> Result<(), String> {
    let mut dry_run = false;
    let mut once = false;
    let mut interval_secs: u64 = 60;
    let mut i = 0;
    while i < rest.len() {
        match rest[i].as_str() {
            "--dry-run" => dry_run = true,
            "--once" => once = true,
            "--interval" => {
                interval_secs = rest
                    .get(i + 1)
                    .and_then(|v| v.parse().ok())
                    .ok_or("--interval needs a number of seconds")?;
                i += 1;
            }
            other => return Err(format!("unknown option: {other}")),
        }
        i += 1;
    }

    let token = env::var("X_USER_ACCESS_TOKEN")
        .ok()
        .filter(|v| !v.trim().is_empty())
        .ok_or("X_USER_ACCESS_TOKEN is not set")?;
    let my_user_id = env_or("X_USER_ID", "");
    if my_user_id.is_empty() && !dry_run {
        return Err("X_USER_ID is not set (needed for block calls)".into());
    }

    let api = HttpXApi::new(token, my_user_id.clone());
    let drafter = build_drafter();
    let mut store = Store::open(&db_path()).map_err(|e| e.to_string())?;
    let cfg = EngineConfig {
        my_user_id,
        policy: Policy::default(),
        dry_run,
    };
    if dry_run {
        println!("Dry run: reads and drafts happen, nothing is sent to X.");
    }

    loop {
        let mut engine = Engine::new(&api, &drafter, &mut store, cfg.clone());
        match engine.run_cycle() {
            Ok(r) => println!(
                "cycle: received={} replied={} held={} blocked={} opted_out={} skipped={} cost={}",
                r.received,
                r.replied,
                r.held,
                r.blocked,
                r.opted_out,
                r.skipped,
                cost::format_usd(r.cost_micros)
            ),
            Err(e) => eprintln!("cycle failed: {e}"),
        }
        if once {
            return Ok(());
        }
        thread::sleep(Duration::from_secs(interval_secs));
    }
}
