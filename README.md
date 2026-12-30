# XGuard

XGuard is a Windows desktop app in Rust. It reads incoming X direct messages, scores them 0.00–1.00 for scam risk, replies to real people with an AI Provider, blocks scammers, holds uncertain senders for review, and exports report packs for manual reporting in the X app. X has no report API. XGuard never scripts the X website.

Authors: Gabriel Dungan <gjdunga@gmail.com>, DunganSoft Technologies <support@dstaftn.net>. License: GPL-3.0-only.

## Status

XGuard v2 is under construction. The spec and tickets are in `.scratch/xguard-v2/`. Domain terms are in `GLOSSARY.md`. Decisions are in `docs/adr/`.

## Build and test

The Windows build needs the MSVC build tools and Perl on `PATH` (the vendored OpenSSL in SQLCipher builds with it).

```sh
cargo build
cargo test
```

The app is `target/debug/xguard.exe` (or `target/release/xguard.exe` with `--release`).

## Data folder

By default, XGuard keeps its encrypted database, key file, and logs in `%APPDATA%/DunganSoft/XGuard`. Set `XGUARD_DATA_DIR` to use a different folder (for tests, for example).

## Planned modes

- No arguments: the GUI opens (tabs: Messages, Senders, Rules, Providers, Settings, Log), with a tray icon.
- `xguard run --headless`: no main window, tray icon with "Open GUI" and "Exit".
- CLI commands: `allow`, `unallow`, `allowlist`, `review`, `blocked`, `unblock`, `unhold`, `cost`, `report`, `draft`, `check-db`, `repair-db`, `check-update`.

## Notable Person List

The starter list is `data/notable_people.csv`, built from Wikidata (CC0). See `data/README.md`.

## License

GPL-3.0-only. See `LICENSE`.
