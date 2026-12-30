# 12 — Updates from GitHub releases with PGP verify

Status: ready-for-agent

Dependencies: 02, 06 (for UI hook, ticket 10 wires the buttons).

## Goal

Implement the update half of ADR 0006.

## Work

`src/updates.rs`:

- `check_for_update(repo, current_version, transport) -> Result<Option<ReleaseInfo>, String>`: GET `https://api.github.com/repos/{repo}/releases/latest` with User-Agent `XGuard/<version>`; parse tag (strip leading `v`), name, notes, assets. SemVer compare; return Some only when newer. Repo from settings, default `gjdunga/Xguard`.
- Asset pick: Windows `xguard.exe` and `xguard.exe.asc`; fail with clear message if missing.
- `SignatureVerifier` trait: `verify(bytes, sig, public_key) -> Result<(), String>`. Real impl uses a PGP crate with the built-in public key `assets/release_signing_key.asc` (Gabriel's public key exported into repo, public only). Test fake.
- `install_update(download_url, verifier, transport) -> Result<PathBuf, String>`: download to temp, verify signature BEFORE touching the exe, write `xguard.exe.new`, caller restarts.
- Background thread does download; UI shows progress and asks to restart.
- Check timing: only on app start and on button press.

## Done when

- Tests: version compare (old/new/equal/v-prefix), release parse, missing asset error, bad signature rejected and old exe untouched, good signature accepted (fake verifier), transport error handled.
- No network in tests.
- `cargo test` passes for `tests/updates.rs`.

## Files owned

`src/updates.rs`, `assets/release_signing_key.asc`, `tests/updates.rs`.
