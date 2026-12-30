# XGuard v2 Spec — GUI rebuild against the ADRs

Status: ready-for-agent

## Goal

Rebuild XGuard as a Windows desktop GUI app in Rust. It reads incoming X direct messages, scores them 0.00–1.00 for scam risk, replies to real people with an AI Provider, blocks scammers, holds uncertain senders for review, and exports report packs for manual reporting in the X app. X has no report API; XGuard never scripts the X website.

## Source of truth

- `GLOSSARY.md` — domain terms. Use these words in code and UI.
- `docs/adr/0001`..`0008` — accepted decisions.
- This spec and tickets 01–16.

## Hard rules

- Language: Rust only. License GPL-3.0-only. Authors: "Gabriel Dungan <gjdunga@gmail.com>", "DunganSoft Technologies <support@dstaftn.net>".
- Commits must be PGP signed by Gabriel's key. No AI attribution in commits, code, docs, or credits. Authors are only Gabriel J. Dungan and DunganSoft Technologies.
- Secrets never go in logs, report packs, CSV exports, or git.
- Every external boundary (X API, AI providers, DPAPI, GitHub, clock) has a trait so tests use fakes. Tests never touch the network.
- Plain, simple English in UI text and docs.

## Architecture (file ownership for tickets)

- `src/domain.rs` — shared types (ScamScore, ScoreBand, Thresholds, Verdict, Rule kinds, ...)
- `src/app_dir.rs` — app data folder, paths, single instance
- `src/crypto.rs` — database key, DPAPI, Argon2id wrap
- `src/store/*` — encrypted SQLite, migrations, settings, secrets, wipe, check/repair
- `src/scoring/*` — rules pipeline, profile trust, tactic rules, learned rules, notable list
- `src/ai/*` — provider protocols and rotation
- `src/xapi/*` — X API v2 client, parsing, media, cost
- `src/photos.rs` — photo hashes and shared-photo penalty
- `src/engine.rs` — DM processing flow
- `src/logger.rs` — levels and rotating file
- `src/updates.rs` — GitHub update check, PGP verify, replace
- `src/gui/*` — eframe app and tabs
- `src/main.rs` — mode dispatch: GUI default, `run --headless`, CLI commands
- `data/notable_people.csv` — starter list, `name,aliases` UTF-8

## Ticket order and parallel work

01 must land first (Cargo, layout, app_dir, icons, license, authors).
After 01, these can run in parallel: 03 (domain), 13 (logger).
Then: 02 (store) needs 03. 04 (scoring rules) needs 03. 06 (AI providers) needs 03. 07 (X client) needs 03. 14 (tests/CI) can start after 01. 16 (notable CSV) is already built.
Then: 05 (learned rules + notable list) needs 02+03+04. 08 (engine) needs 02+03+04+05+06+07. 09 (photos) needs 02+07. 12 (updates) needs 02. 10 (GUI) needs all UI-facing pieces but can build tabs against traits early. 11 (headless + CLI) needs 02+08+10. 15 (remove v1) needs 02+03+04+06+07+08. 14 finally gates all.

Each ticket lists its Dependencies, Files it owns, and Done when.
