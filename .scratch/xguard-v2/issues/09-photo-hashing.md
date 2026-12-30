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
- Photo Trust score for one photo: no shared photo = 1.00, 2 distinct sender accounts = 0.60, 3+ accounts = 0.20, photo from a blocked sender = 0.00. No photo = 1.00. Count distinct senders via the `messages`/`photos` join.
- Shared Photo Penalty: if Photo Trust is below the Photo Trust slider cut-off (from settings, default Medium), the penalty lowers Profile Trust: 2 accounts -> small (default 0.20), 3+ accounts -> large (default 0.45), blocked sender -> large at once. Penalty values are editable in settings. If Photo Trust is at or above the cut-off, no penalty.
- Return both the Photo Trust score and the penalty to the scoring pipeline (ticket 04). Photo Trust is an input to the Message Decision.

## Done when

- Tests: phash same image matches itself; near-identical (one pixel changed) matches within 5 bits; different images do not; sha exact match; Photo Trust values map to 1.00 / 0.60 / 0.20 / 0.00; no photo = 1.00; below the Photo Trust cut-off gives the penalty (small for 2, large for 3+, large for blocked sender); at or above the cut-off gives no penalty; fetch failure is non-fatal; size cap enforced; no image bytes stored in DB.
- `cargo test` passes for `tests/photos.rs`.

## Files owned

`src/photos.rs`, `tests/photos.rs`.
