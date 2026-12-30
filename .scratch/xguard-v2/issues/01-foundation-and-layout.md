# 01 — Foundation: Cargo, layout, app data paths, icons, license

Status: ready-for-agent

Dependencies: none.

## Goal

Set up the v2 project baseline so other tickets can work in parallel.

## Work

- Update `Cargo.toml`: authors `["Gabriel Dungan <gjdunga@gmail.com>", "DunganSoft Technologies <support@dstaftn.net>"]`, license `GPL-3.0-only`, description for the GUI app.
- Add dependencies: `eframe = 0.38` (same features as TorTray), `tray-icon = 0.29`, `png`, `rusqlite` with `bundled-sqlcipher`, `argon2`, `sha2`, `image`, `ureq` (json), `serde`, `serde_json`, `log`, `single-instance`, `directories`, `thiserror`, `anyhow`, `windows` (DPAPI only, cfg windows), a minimal PGP verify crate or `sequoia`/`pgp` crate for update signature check (pick one that builds cleanly on Windows). Keep it lean; no web view, no async runtime unless needed.
- Add `LICENSE` (GPL-3.0-only text) and `README.md` update for v2 (short).
- `src/app_dir.rs`: `AppDirs` struct with data dir, db path, key path, log dir, reading `XGUARD_DATA_DIR` override for tests. Default `%APPDATA%/DunganSoft/XGuard`. Function to create dirs.
- `src/domain.rs` stub with core types if not created yet by ticket 03 (coordinate: ticket 03 owns the full file; 01 only creates an empty module).
- Assets: `assets/icon.png` (app/tray icon, 256x256), `assets/icon-small.png` (32x32) generated with the `png` crate or a small generator binary; GUI uses them.
- `src/lib.rs`: declare all module names from the spec (empty stubs allowed), so parallel tickets only edit their own files.
- `.gitignore`: add `*.db`, `*.db.bak`, `*.db-wal`, `*.db-shm`, `*.key`, `reports/`, `/target` (keep existing entries).

## Done when

- `cargo check` passes on Windows with the new deps.
- `AppDirs` has unit tests for default and override paths (no filesystem writes outside a temp dir).
- Icon files exist and are valid PNGs.
- No network calls or secrets in tests.

## Files owned

`Cargo.toml`, `Cargo.lock`, `LICENSE`, `README.md`, `.gitignore`, `src/lib.rs`, `src/app_dir.rs`, `assets/`.
