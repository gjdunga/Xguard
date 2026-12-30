# 02 — Encrypted SQLite store, key management, migrations

Status: ready-for-agent

Dependencies: 01, 03.

## Goal

Implement ADR 0004 and the storage half of ADR 0006.

## Work

- `src/crypto.rs`:
  - `DatabaseKey` (32 random bytes, hex), generated at first run.
  - `KeyProtector` trait: `protect(&[u8]) -> Result<Vec<u8>>`, `unprotect(&[u8]) -> Result<Vec<u8>>`. Real impl uses Windows DPAPI (`CryptProtectData`/`CryptUnprotectData`, current-user scope, no entropy or fixed app entropy). Test fake is identity or XOR.
  - `wrap_with_passphrase(key, passphrase) -> blob` and `unwrap`: Argon2id with random salt, store salt + nonce + digest in a small versioned text/JSON blob. Wrong passphrase = clear error, no panic.
  - Passphrase state: `None` (key file protected only by DPAPI), `Set` (key file needs passphrase too).
- `src/store/mod.rs`: open SQLCipher database with `PRAGMA key = ...` (raw key pragma), `PRAGMA foreign_keys = ON`, WAL if compatible with SQLCipher build.
- `src/store/journal.rs`: the `Journal` interface (trait) plus two adapters: the SQLite adapter and an in-memory adapter for tests. Callers (engine, report, GUI, CLI) depend on `Journal`, not on SQLite. Its small interface uses domain operations: record_message, sender_state, block_sender, hold_sender, allowlist add/remove/list, blocked/review lists, settings, secrets, costs, wipe. SQL, verdict text mapping, and bool/int mapping stay inside. Tests run the engine against the in-memory adapter without a database file.
- `src/store/migrations.rs`: `PRAGMA user_version`; ordered migration list; run in one transaction; before migrating copy db to `xguard.db.bak`; on failure restore backup and return error. `schema_version()` helper.
- `src/store/schema.rs` (v1 of v2): tables `settings(key TEXT PRIMARY KEY, value TEXT NOT NULL)`, `secrets(name TEXT PRIMARY KEY, value BLOB NOT NULL)`, `messages`, `senders`, `rules` (source: builtin|learned|tactic), `notable_people(name, aliases)`, `photo_hashes`, `provider_calls` or cost table, `costs(item, micros, at)`, `whitelist(username)`, `photos(sha256, phash, media_key)`. Align column names with the types in `src/domain.rs` (from ticket 03). Keep timestamps as UTC ISO-8601 text.
- `src/store/settings.rs`: typed get/set for settings rows (JSON values), including the four thresholds (Rules, AI, Final, Photo Trust), provider mode, log settings, update repo, list refresh cycle, image fetch mode, shared-photo penalties, caps.
- `src/store/secrets.rs`: get/set/delete secret by name (X token, refresh token, provider keys); never log values.
- `src/store/maintenance.rs`: `check_database()` runs `PRAGMA integrity_check`; `repair()` reindexes and drops broken review rows, returns a report; `wipe_all(app_dirs, protector)` deletes db, backups, key file, logs after explicit confirm flag.
- `src/store/check_repair.rs` optional split.
- Open flow: load key file (if missing, create key + file), unwrap with passphrase if set, open DB, run migrations. Export `KeyStore` seam so tests use temp dirs and a fake protector.

## Done when

- Tests (in-memory or temp file under `std::env::temp_dir()`): fresh DB creates key file and schema; reopen works; wrong passphrase fails cleanly; set/change/remove passphrase writes a new blob that still opens the DB; settings round-trip; secrets round-trip; migration backup restored on forced failure; integrity check and repair run; wipe removes files.
- `cargo test` for the store test file passes.

## Files owned

`src/crypto.rs`, `src/store/*` (including `src/store/journal.rs`), `tests/store_v2.rs`, `tests/crypto.rs`, `tests/journal.rs`.
