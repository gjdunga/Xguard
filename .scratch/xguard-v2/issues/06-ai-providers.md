# 06 — AI Providers: three protocols, scoring, drafting, rotation

Status: ready-for-agent

Dependencies: 01, 03 (and 02 for provider config storage; if 02 is not ready, use a trait `ProviderStore`).

## Goal

Implement ADR 0003: three protocols, ordered providers, three modes, rules fallback.

## Work

`src/ai/mod.rs`:

- `AiProvider` trait: `score(ctx: &ScoreRequest) -> Result<ScamScore, String>` and `draft(ctx: &DraftContext) -> Result<String, String>`. Or one trait `complete(system, user, max_tokens) -> Result<String, String>` plus higher-level helpers that parse JSON score `{"score": 0.00}` and plain reply text. Keep system prompts here:
  - Scoring prompt: returns only JSON `{"score": 0.00, "reason": "..."}`, 0 = clean, 1 = confirmed scam, no text outside JSON.
  - Draft prompt: short, friendly, no links, emails, phones, no promises of money or account help, no claiming X support; first reply to a stranger ends "Reply STOP if you do not want more messages."
- `is_safe_reply(text)` from v1 moved here (no links, no off-X invites, non-empty).
- Protocol implementations each a struct with base_url, model, key, and a `Transport` trait (GET/POST JSON) for tests:
  - OpenAI-compatible: `POST {base}/chat/completions`, Bearer key, parse `/choices/0/message/content`.
  - Anthropic: `POST {base}/v1/messages` (base default `https://api.anthropic.com`), headers `x-api-key`, `anthropic-version: 2023-06-01`, body `{model, max_tokens, system, messages:[{role:user, content}]}`, parse `/content/0/text`.
  - Gemini: `POST {base}/v1beta/models/{model}:generateContent?key=...` (base default `https://generativelanguage.googleapis.com`), body `{contents:[{parts:[{text}]}], systemInstruction:{parts:[{text}]}}`, parse `/candidates/0/content/parts/0/text`.
- `CompletionRouter`: holds ordered list of `(provider_id, protocol impl)` and `ProviderMode { Failover, RoundRobin { cursor }, EveryNCalls { n, count } }`. It persists the cursor/count through a small `RouterState` stored via settings (optional; keep in memory + save on change). On all failures return Err; callers fall back to rules. Record each attempt result for logs (no keys).
- Load providers from store settings/secrets: `AiProviderConfig` (name, protocol, base_url, model) + key secret. Active order list in settings.

## Done when

- Tests with fake transport: each protocol builds the right URL, headers, body and parses its response; bad JSON or missing content returns Err.
- Failover tries next on error; round robin rotates; every-N calls switches after N; all fail returns Err.
- Draft safety check rejects links and approvals.
- Score parsing clamps 0..1 and rejects out-of-range or non-JSON.
- `cargo test` passes for `tests/ai.rs`.

## Files owned

`src/ai/*`, `tests/ai.rs`.
