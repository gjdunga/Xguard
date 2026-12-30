# 04 — Scoring pipeline and Message Decision

Status: ready-for-agent

Dependencies: 01, 03.

## Goal

Implement ADR-0002 so rules, Profile Trust, and Photo Trust turn a message and profile into a Scam Score 0.00–1.00, and one pure Message Decision module routes each message.

## Work

`src/scoring/mod.rs`:

- Separate scoring modules, combined by a small function:
  - **Rule points** `rule_points(text) -> (ScamScore, Vec<RuleHit>)`: builtin keyword rules as 0..1 fractions (text signals up to ~0.60). Signals: money/credentials, crypto pitch, support impersonation, off-X move, link, urgency.
  - **Profile Trust** `profile_trust(profile, tactic_hits, photo_penalty) -> ProfileTrust`: 0.00–1.00 from visible facts (verified raises, account age over 1 year raises, under 3 months lowers, followers, profile image, bio). Tactic Rules **lower** trust. The Shared Photo Penalty lowers trust when Photo Trust is below the Photo Trust slider cut-off.
- Final score: `clamp(rule_points − trust × 0.30)`, so full trust lowers the score by up to 0.30, never below 0.00 or above 1.00.
- `ScoringConfig` holds notable matcher, shared-photo penalty values, "young account" (30 days), "old account" (365 days), "few followers" (10), and the Photo Trust slider cut-off.
- `Scoring { score: ScamScore, trust: ProfileTrust, hits: Vec<RuleHit>, source: ScoreSource }`.

`src/scoring/tactic.rs`:

- Tactic Rules that lower Profile Trust (sensitivity multiplier): notable-name match (big), notable name on young or small account (extra), scam name words (`official`, `real`, `backup`, `private`, `support`, `team`, `admin`, `manager`, `agency`, `booking`), adult/fan words (`onlyfans`, `fansly`, `fanvue`, `subscribe`, `join my page`, `check my bio`, `link in bio`, `premium snap`), flattery/romance bait ("you look amazing", "I'm single", "let's talk on another app"), shared-photo penalty.
- Inputs: cleaned text, profile, notable-name match, optional shared-photo penalty.

`src/scoring/decision.rs` — the **Message Decision** module (pure, no DB, no network):

- `decide(message, profile, sender_state: &SenderState, thresholds: &Thresholds) -> Decision`, where `Decision { flow: Flow, score, hits }` owns:
  - opt-out words → OptOut action;
  - Whitelist bypass (no Rules, no cap);
  - rules route from `thresholds.rules` and `thresholds.ai`: rules score >= Rules cut-off → BlockByRules; >= AI cut-off → AskAi; else Clean;
  - after an AI score: scam if `max(rules_score, ai_score) >= thresholds.rules.cutoff()`;
  - Clean path: Sender Average compared to `thresholds.final` cut-off (at or above → block); reply if under cap (stranger 3, trusted 20), else hold for review.
- The engine (ticket 08) only executes the returned effects.

## Done when

- Tests: scam keyword message scores high; clean "hi thanks" scores low; verified + old account raises trust and lowers score; young + notable name lowers trust; tactic words lower trust; shared-photo penalty lowers trust only when Photo Trust is below the Photo Trust cut-off; Photo Trust values map to 1.00 / 0.60 / 0.20 / 0.00; thresholds route to BlockByRules / AskAi / Clean at boundaries (0.50/0.60/0.70/0.80/0.90); `max(rules, ai)` verdict uses the Rules cut-off; trust never makes score negative or > 1; Message Decision covers opt-out, Whitelist bypass, caps, and Sender Average.
- Existing v1 classifier tests are replaced or removed (do not keep dead v1 rules).

## Files owned

`src/scoring/mod.rs`, `src/scoring/tactic.rs`, `src/scoring/decision.rs`, `tests/scoring.rs`, `tests/decision.rs`.
