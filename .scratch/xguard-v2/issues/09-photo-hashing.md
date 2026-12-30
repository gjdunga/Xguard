# 09 — Photo hashing and shared-photo penalty

Status: ready-for-agent

Dependencies: 02, 07.

## Goal

Implement ADR 0007.

## Work

`src/photos.rs`:

- `sha256_hex(bytes)` and `phash64(bytes) -> Result<u64, String>`: use `image` crate to decode; resize to 9x8 grayscale; difference hash (each pixel > right neighbor = 1 bit). Deterministic on PNG/JPEG.
- `hamming(a, b) -> u32`; `is_match(sha_a, ph_a, sha_b, ph_b) -> bool` = sha equal OR hamming <= 5.
- `PhotoPipeline` trait used by engine: `process(message, media_url, store) -> PhotoResult { new, shared_accounts: u32, from_blocked_sender: bool }`.
- Fetch image once per `media_key` (store in `photos` table with sha256, phash, media_key, first_seen, source URL hash — do not store image bytes). Download via ureq with size cap (e.g. 8 MB) and content-type check. Fetch mode `Inline` (media URL came in poll expansions) vs `MediaLookup` (call `XApi::get_media_url`); bill READ_MEDIA in lookup mode only. If fetch fails, return no photo and continue.
- Shared-photo penalty: map hash to distinct sender IDs via `messages`/`photos` join; 2 distinct senders -> small penalty, 3+ -> large, blocked sender's photo -> large immediately. Penalty values come from settings.

## Done when

- Tests: phash same image matches itself; near-identical (one pixel changed) matches within 5 bits; different images do not; sha exact match; shared-account counts 1/2/3; blocked sender forces large penalty; fetch failure is non-fatal; size cap enforced; no image bytes stored in DB.
- `cargo test` passes for `tests/photos.rs`.

## Files owned

`src/photos.rs`, `tests/photos.rs`.
