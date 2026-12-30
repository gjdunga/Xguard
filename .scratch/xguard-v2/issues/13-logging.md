# 13 — Logging: five levels and user-sized rotating file

Status: ready-for-agent

Dependencies: 01.

## Goal

Implement ADR 0005.

## Work

`src/logger.rs`:

- Levels: Error, Warn, Notice, Debug, Trace (custom `log::Log` impl mapping `log` levels: Error->Error, Warn->Warn, Info->Notice, Debug->Debug, Trace->Trace).
- Writes to `<app data>/logs/xguard.log` by default. Rotates when file size >= configured max bytes (default 5 MB), keeps configured old files (default 3), names `xguard.log.1`..`.N`.
- Config `LogConfig { level, max_bytes, keep_files }` loaded from store after unlock; before unlock logs go to stderr/console only.
- Also sends lines to an in-memory ring buffer (e.g. last 1000 lines) for the GUI Log tab; exposes a receiver/iterator.
- Never log secret values (add `redact` helper; tests assert token string is absent from log output).

## Done when

- Tests: level filter works; rotation creates .1 and drops oldest beyond keep count; max bytes honored; ring buffer keeps last N; redaction hides a key.
- `cargo test` passes for `tests/logger.rs`.

## Files owned

`src/logger.rs`, `tests/logger.rs`.
