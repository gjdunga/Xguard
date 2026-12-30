# 07 — X API v2 client: poll, profile, send, block, media, cost

Status: ready-for-agent

Dependencies: 01, 03.

## Goal

Harden the real X client for v2 (ADR 0002, ADR 0007).

## Work

`src/xapi/mod.rs`:

- The `XApi` interface is owned here (not in `engine.rs`): `poll_messages(since_id: Option<&str>) -> Result<PollResult, String>`, `get_profile`, `send_reply`, `block_user`, `get_media_url(media_key) -> Result<Option<String>, String>`.
- A billing adapter wraps the real HTTP adapter and bills every call once, from the cost table in `src/cost.rs`: poll event read, read user, send, block, media lookup. The fake adapter in tests bills nothing. The engine never calls billing code itself. Dry-run still bills reads and never bills sends or blocks.
- `PollResult { messages: Vec<IncomingMessage>, newest_event_id: Option<String> }`. Incoming message carries `media_keys: Vec<String>`.
- HTTP impl with ureq:
  - Poll: `GET /2/dm_events?event_types=MessageCreate&max_results=100&dm_event.fields=id,text,created_at,sender_id,conversation_id,attachments&expansions=sender_id,attachments.media_keys&user.fields=username&media.fields=url,preview_image_url,type` plus `since_id` when known. If `expansions=attachments.media_keys` is rejected by X (check real error), fall back to poll without media expansion and use `get_media_url`.
  - Send: `POST /2/dm_conversations/{conversation_id}/messages` body `{text}`.
  - Block: `POST /2/users/{my_id}/blocking/{target_id}`.
  - Media lookup: `GET /2/media/{media_key}?media.fields=url,preview_image_url,type`.
  - Headers: `Authorization: Bearer <user token>`.
- Rate limits: read `x-rate-limit-remaining` and `x-rate-limit-reset` (and 429). Return a typed error `RateLimited { reset_epoch }` as part of the error string/struct so the loop can sleep. Do not retry blindly in the client.
- Token refresh (ADR 0004/Q5 from grilling): if a refresh token exists and access token expired, `POST https://api.x.com/2/oauth2/token` with `grant_type=refresh_token`, client id (public client), refresh token; save new access + refresh token via a `TokenSink` trait. Keep refresh optional and testable.
- Parsers pure (`parse_dm_events`, `parse_profile`, `parse_media_url`) with tests covering media keys, usernames, and error JSON.
- Cost items and micro-dollar table kept in `src/cost.rs`: send 15_000, read event 10_000, read user 10_000, block 15_000, media lookup = add constant `READ_MEDIA = 5_000` (mark as estimate with a TODO to confirm from X docs) and `format_usd`. The billing adapter (not the engine) applies these.
- Account age from `created_at` using injected "now" for tests.

## Done when

- Parser tests pass for messages with and without media, profile fields, media URL lookup.
- Billing tests: the billing adapter bills each call once with the right item; the fake adapter bills nothing; dry-run bills reads only.
- `xapi` does not import `engine`.
- Rate limit error surfaces reset time; refresh request body built correctly in test.
- `cargo test` passes for `tests/xapi.rs`.

## Files owned

`src/xapi/*`, `src/cost.rs`, `tests/xapi.rs`.
