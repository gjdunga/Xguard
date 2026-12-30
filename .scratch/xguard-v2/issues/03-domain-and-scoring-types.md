# 03 — Domain types for scores, sliders, rules, providers

Status: ready-for-agent

Dependencies: 01.

## Goal

Replace the v1 `model.rs`, `policy.rs`, `rules.rs` shapes with the ADR 0002 model. Keep names aligned with `GLOSSARY.md`.

## Work

`src/domain.rs`:

- `ScamScore(f32)` in 0.00..=1.00 with clamping, `Display` as two decimals, `Ord` helpers.
- `ScoreBand { Low, SemiLow, Medium, MediumHigh, High }` with `cutoff() -> ScamScore` (0.90, 0.80, 0.70, 0.60, 0.50) and `label()`.
- `Thresholds { rules: ScoreBand, ai: ScoreBand, final: ScoreBand, photo: ScoreBand }`, default Medium for all. The four Threshold Sliders. For `photo` only, "below cut-off" triggers the penalty, so Low catches more and High catches fewer.
- `PhotoTrust(f32)` in 0.00..=1.00 with helper constructors (None=1.00, SharedByTwo=0.60, SharedByThreeOrMore=0.20, BlockedSender=0.00).
- `SenderState { allowlisted: bool, opted_out: bool, blocked: bool, replies_sent: u32, average: SenderAverage }`.
- `Flow { BlockByRules, AskAi, Clean }` (routing before any AI call) and the post-AI verdict rule: scam if `max(rules_score, ai_score) >= thresholds.rules.cutoff()`.
- `ProfileTrust { score: ScamScore, factors: Vec<TrustFactor> }` where trust is 0..1, high trust lowers scam score. `TrustFactor { name, weight, note }`.
- `SenderAverage { average: ScamScore, count: u32 }`.
- `Verdict { Clean, Scam }` or keep `Unknown` for legacy? Use new: `Verdict { Reply, HoldForReview, Block, OptOut }` for decisions and `MessageClass { Clean, Scam }` for scoring. Keep `IncomingMessage`, `SenderProfile` with new fields: `verified: bool`, `verified_type` optional, `account_age_days`, `followers`, `following`, `has_profile_image`, `bio`, plus `photo_url`/`media_keys` in a new `MessageMedia` struct.
- Rule types: `RuleSource { Builtin, Learned, Tactic }`, `RuleHit { rule_id, label, points: f32, detail }` (points added to scam score, 0..1).
- `AiProviderConfig { id, name, protocol: AiProtocol, base_url, model }` (key in secrets, not here), `AiProtocol { OpenAiCompatible, Anthropic, Gemini }`, `ProviderMode { Failover, RoundRobin, EveryNCalls { n: u32 } }`.
- `AppSettings` struct composed of thresholds, provider mode, active/ordered provider ids, log level and file size/keep count, update repo, list refresh cycle (`Daily, Weekly, Monthly, Never`), image fetch mode (`Inline, MediaLookup`), caps (`stranger_replies=3`, `trusted_replies=20`), shared-photo penalties (small, large as f32 0..1, default 0.20 and 0.45), notable list URL.
- Serialize/deserialize via serde for settings storage.

## Done when

- Unit tests cover ScoreBand cutoffs and labels, score clamping, defaults, four-threshold settings JSON round-trip, provider protocol parse, PhotoTrust constructors.
- No GUI or network code in this ticket.

## Files owned

`src/domain.rs`, `tests/domain.rs`.
