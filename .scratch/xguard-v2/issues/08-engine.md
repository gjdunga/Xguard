# 08 — Engine rewrite against the sliders model

Status: ready-for-agent

Dependencies: 02, 03, 04, 05, 06, 07.

## Goal

Replace the v1 engine with the ADR 0002 flow.

## Work

`src/engine.rs`:

- `EngineConfig { my_user_id, thresholds, caps, dry_run, image_fetch_mode }`.
- The engine executes effects only. It depends on the `Journal` interface (ticket 02) and the X seam (ticket 07), never on SQLite or billing code. The pure **Message Decision** module (ticket 04) chooses the path; the engine carries it out.
- Cycle:
  1. Poll through the X seam with `since_id` from settings (billing is at the X seam: read event per event, read user once per sender per cycle).
  2. Skip own messages, already-seen event IDs, blocked senders.
  3. Save message + optional photo hash and Photo Trust (ticket 09 hook trait `PhotoPipeline`, default no-op).
  4. Build `SenderState` from the Journal and call Message Decision.
  5. Opt-out -> mark and send one ack. Whitelist -> reply via drafter, no Rules, no cap.
  6. BlockByRules -> block and mark. AskAi -> ask the AI module for a score, learn the rule, apply `max(rules, ai) >= Rules cut-off`, then block or reply/hold.
  7. Clean -> update Sender Average, compare to Final cut-off: at or above -> block; below -> reply if under cap, else hold for review.
  8. Reply: draft via the AI module (it guarantees a safe reply, with rules fallback), send unless dry-run, record reply with via.
- Failed send/block holds sender for review and does not bill; never aborts the cycle.
- Dry-run: reads and scores happen; sends/blocks do not; reads are billed through the X seam, sends/blocks are not billed; cap does not count dry-run replies.
- Rate-limited poll: return typed error so headless loop can sleep until reset.
- Report pack export stays (`src/report.rs`) updated for new scores and never includes secrets or keys.

## Done when

- Tests with an in-memory Journal, FakeX, and fake AI: clean stranger gets reply; scam keyword blocks without AI call; mid-band message calls AI and learns rule; AI failure uses rules; whitelist bypasses cap/rules; 4th stranger message held; opt-out ack once; dry-run sends nothing and bills only reads; failed send holds; sender average above final cutoff blocks; learned rule prevents second AI call for same text.
- `cargo test` passes for `tests/engine.rs`.
- `engine.rs` has no SQL strings and no cost constants; tests run against the in-memory `Journal` and a fake X adapter.

## Files owned

`src/engine.rs`, `src/policy.rs` (fold into engine/domain if unused), `src/report.rs`, `tests/engine.rs`, `tests/report.rs`.
