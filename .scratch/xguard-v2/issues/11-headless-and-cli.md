# 11 — One binary: GUI default, headless with tray, CLI commands

Status: ready-for-agent

Dependencies: 02, 08 (and 10 for tray window switch).

## Goal

Implement ADR 0001 mode dispatch and keep the CLI.

## Work

`src/main.rs`:

- No arguments -> GUI (`gui::run`).
- `run [--dry-run] [--once] [--interval SECS] [--headless]`: with `--headless` no main window opens but the tray icon exists with "Open GUI" and "Exit"; poll loop runs on a worker thread. Without `--headless`, the same loop runs inside the GUI process.
- CLI commands kept and updated for the encrypted DB: `allow <username>`, `unallow <username>`, `allowlist`, `review`, `blocked`, `unblock <sender_id>`, `unhold <sender_id>`, `cost`, `report <sender_id> [--out DIR]`, `draft <text>`, `check-db`, `repair-db`, `check-update`. They open the DB (prompting for passphrase on the console if set), run one action, print, exit.
- Passphrase entry: GUI dialog and console prompt (no echo).
- Exit codes: 0 ok, 1 error, 2 bad usage.

## Done when

- `xguard --help` prints commands.
- Tests on argument parsing (pure function `parse_args`) and dispatch for non-network commands against a temp encrypted DB.
- Headless loop stops cleanly on timeout/reset error.

## Files owned

`src/main.rs`, `src/cli.rs`, `tests/cli.rs`.
