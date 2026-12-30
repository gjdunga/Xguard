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

- `src/domain.rs` — shared types (ScamScore, ScoreBand, Thresholds with four sliders, Verdict, Flow, SenderState, Rule kinds, ...)
- `src/app_dir.rs` — app data folder, paths, single instance
- `src/crypto.rs` — database key, DPAPI, Argon2id wrap
- `src/store/*` — encrypted SQLite, migrations, settings, secrets, wipe, check/repair; the `Journal` interface plus two adapters (SQLite and in-memory for tests). Callers depend on `Journal`, not on SQLite.
- `src/scoring/*` — rules pipeline, profile trust (lowered by Tactic Rules), tactic rules, learned rules, notable list, and the pure **Message Decision** module (owns opt-out, Whitelist bypass, caps, Sender Average check, rules/AI/clean route; returns the Flow)
- `src/ai/*` — provider protocols over one `Transport` interface (HTTP and fake adapters), rotation, safe drafts (unsafe AI reply falls back to the rules reply and logs it)
- `src/xapi/*` — the `XApi` interface owned here, X API v2 client, parsing, media, cost table, and the billing adapter that bills every real call once (fake adapter bills nothing)
- `src/photos.rs` — photo hashes, Photo Trust score, Shared Photo Penalty
- `src/engine.rs` — executes the Message Decision's effects only: send, block, hold, save; saves through `Journal`; billing happens at the X seam
- `src/logger.rs` — levels and rotating file
- `src/updates.rs` — GitHub update check, PGP verify, replace
- `src/gui/*` — eframe app and tabs
- `src/main.rs` — mode dispatch: GUI default, `run --headless`, CLI commands
- `data/notable_people.csv` — starter list, `name,aliases` UTF-8

## Architecture decisions from review

- One pure Message Decision module decides one message's fate. The engine only executes effects.
- One `Journal` interface with a SQLite adapter and an in-memory adapter. SQL and type mapping stay inside.
- The X module owns the `XApi` interface. A billing adapter bills every call once.
- One AI module returns only safe drafts. One `Transport` interface serves all three protocols.
- Rule points and Profile Trust are separate. Tactic Rules lower Profile Trust. Final score = clamp(Rule points − trust × 0.30).
- A scam verdict uses the higher of the rules score and the AI score against the Rules cut-off.
- Four Threshold Sliders: Rules, AI, Final (Sender Average), and Photo Trust. Photo Trust is 1.00 (no photo or no share), 0.60 (2 accounts), 0.20 (3+ accounts), 0.00 (blocked sender). Below the Photo Trust cut-off, the Shared Photo Penalty lowers Profile Trust. For this slider only, Low catches more and High catches fewer.

## Ticket order and parallel work

01 must land first (Cargo, layout, app_dir, icons, license, authors).
After 01, these can run in parallel: 03 (domain), 13 (logger).
Then: 02 (store) needs 03. 04 (scoring rules) needs 03. 06 (AI providers) needs 03. 07 (X client) needs 03. 14 (tests/CI) can start after 01. 16 (notable CSV) is already built.
Then: 05 (learned rules + notable list) needs 02+03+04. 08 (engine) needs 02+03+04+05+06+07. 09 (photos, Photo Trust) needs 02+07. 12 (updates) needs 02. 10 (GUI) needs all UI-facing pieces but can build tabs against traits early. 11 (headless + CLI) needs 02+08+10. 15 (remove v1) needs 02+03+04+06+07+08. 14 finally gates all.

Each ticket lists its Dependencies, Files it owns, and Done when.
