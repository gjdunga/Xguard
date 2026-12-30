# 14 — CI, release workflow, and full test gate

Status: ready-for-agent

Dependencies: 01 (can start early; final run after all other tickets).

## Goal

Add CI and the release pipeline so tagged releases produce signed artifacts the updater can verify.

## Work

- `.github/workflows/ci.yml`: on push/PR, Windows runner, `cargo fmt --check`, `cargo clippy -- -D warnings` (allow documented lints if unavoidable), `cargo test`.
- `.github/workflows/release.yml`: on tag `v*`, build `--release` on Windows, rename to `xguard.exe`, sign `xguard.exe` with the PGP key from repository secrets (`GPG_PRIVATE_KEY`, `GPG_PASSPHRASE`) as detached `xguard.exe.asc`, check that `assets/release_signing_key.asc` matches the public key of that signing secret and fail if it differs, create a GitHub Release with notes + both assets. Also attach `data/notable_people.csv`? No — the raw file in repo is enough.
- README: dev setup, build, test, signing note, where keys live, update flow.
- Remove dead v1 code and old CLI-only docs from README once tickets land.
- Final gate: full `cargo test` green, `cargo build --release` ok, no secrets in repo (`git grep` check for keys).

## Done when

- Workflows are valid YAML and reference the right paths.
- Local commands in README work.
- Full test suite passes.

## Files owned

`.github/workflows/*`, `README.md` (final pass).
