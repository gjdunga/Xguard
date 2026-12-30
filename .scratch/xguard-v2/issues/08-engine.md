# 08 — Engine rewrite against the sliders model

Status: ready-for-agent

Dependencies: 02, 03, 04, 05, 06, 07.

## Goal

Replace the v1 engine with the ADR 0002 flow.

## Work

`src/engine.rs`:

- `EngineConfig { my_user_id, thresholds, caps, dry_run, image_fetch_mode }`.
- Cycle:
  1. Poll with `since_id` from settings (pay READ_DM_EVENT per event, READ_USER once per sender per cycle).
  2. Skip own messages, already-seen event IDs, blocked senders.
  3. Save message + optional photo hash (ticket 09 hook trait `PhotoPipeline`, default no-op).
  4. Opt-out words: mark, send one ack, done.
  5. Whitelist: bypass rules and cap, reply via drafter.
  6. `score_message` with notable list and shared-photo penalty.
  7. Flow from thresholds: BlockByRules -> block and mark; AskAi -> ask router for score, learn rule, combine (max), then decide; Clean -> reply.
  8. Message class Scam -> block (unless dry-run), bill BLOCK_USER, no reply.
  9. Clean -> update Sender Average from stored message scores; compare average to thresholds.final cutoff: at or above -> block; below -> reply if under cap else hold for review.
  10. Reply: draft via router (rules fallback), safety check, send (unless dry-run), bill SEND_DM, record reply with via.
- Failed send/block holds sender for review and does not bill; never aborts the cycle.
- Dry-run: reads and scores happen; sends/blocks do not; no send/block cost is billed; cap does not count dry-run replies.
- Rate-limited poll: return typed error so headless loop can sleep until reset.
- Report pack export stays (`src/report.rs`) updated for new scores and never includes secrets or keys.

## Done when

- Tests with FakeX and fake AI: clean stranger gets reply; scam keyword blocks without AI call; mid-band message calls AI and learns rule; AI failure uses rules; whitelist bypasses cap/rules; 4th stranger message held; opt-out ack once; dry-run sends nothing and bills only reads; failed send holds; sender average above final cutoff blocks; learned rule prevents second AI call for same text.
- `cargo test` passes for `tests/engine.rs`.

## Files owned

`src/engine.rs`, `src/policy.rs` (fold into engine/domain if unused), `src/report.rs`, `tests/engine.rs`, `tests/report.rs`.
