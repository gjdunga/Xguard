# 04 — Scoring pipeline: rules, profile trust, tactic rules

Status: ready-for-agent

Dependencies: 01, 03.

## Goal

Implement the scoring math of ADR 0002 so rules turn a message and profile into a Scam Score 0.00–1.00.

## Work

`src/scoring/mod.rs`:

- `pub fn score_message(profile: &SenderProfile, message: &IncomingMessage, config: &ScoringConfig) -> Scoring` where `Scoring { score: ScamScore, trust: ProfileTrust, hits: Vec<RuleHit>, source: ScoreSource }`.
- Builtin keyword rules rewritten for 0..1 points (map v1 weights to fractions; text signals up to ~0.60, profile signals up to ~0.30). Signals: money/credentials, crypto pitch, support impersonation, off-X move, link, urgency.
- `ScoringConfig` holds notable list, notable names matcher, shared-photo penalty values, threshold of "young account" (30 days) and "old account" (365 days), "few followers" (10).
- Trust is computed separately from visible facts: verified raises trust, age over 1 year raises, under 3 months lowers, followers, image, bio. Trust lowers the scam score: final score = clamp(base + tactic - trust_adjust).
- Pipeline function `classify_flow(rules_score, trust, thresholds) -> Flow { BlockByRules, AskAi, Clean }`:
  - rules_score >= thresholds.rules.cutoff() -> BlockByRules
  - rules_score >= thresholds.ai.cutoff() -> AskAi
  - else Clean
- `after_ai(rules_score, ai_score, thresholds) -> MessageClass`: take the higher score; >= final cutoff? No — final slider is for Sender Average; document clearly: message is scam if max(rules, ai) >= thresholds.rules.cutoff(), else clean. Keep function small and tested.
- Pure functions, no DB, no network.

`src/scoring/tactic.rs`:

- Tactic rules with a sensitivity multiplier: notable-name match (big), notable name on young or small account (extra), scam name words (`official`, `real`, `backup`, `private`, `support`, `team`, `admin`, `manager`, `agency`, `booking`), adult/fan words (`onlyfans`, `fansly`, `fanvue`, `subscribe`, `join my page`, `check my bio`, `link in bio`, `premium snap`), flattery/romance bait ("you look amazing", "I'm single", "let's talk on another app"), shared-photo penalty hook.
- Inputs: cleaned text, profile, notable-name match, optional shared-photo penalty.

## Done when

- Tests: scam keyword message scores high; clean "hi thanks" scores low; verified + old account lowers score; young + notable name raises it; tactic words raise it; thresholds route to BlockByRules / AskAi / Clean at boundaries (0.50/0.60/0.70/0.80/0.90); trust never makes score negative or > 1.
- Existing v1 classifier tests are replaced or removed (do not keep dead v1 rules).

## Files owned

`src/scoring/mod.rs`, `src/scoring/tactic.rs`, `tests/scoring.rs`.
