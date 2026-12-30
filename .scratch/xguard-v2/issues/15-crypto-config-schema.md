# 15 — Cross-cutting: remove v1 code and align DB schema

Status: ready-for-agent

Dependencies: 02, 03, 04, 06, 07, 08.

## Goal

Keep the repo clean after the rebuild: no v1 modules left behind.

## Work

- Delete old `src/model.rs`, `src/policy.rs`, `src/rules.rs`, `src/drafter.rs` once their replacements exist (03, 04, 06, 08).
- Update `src/lib.rs` module list to exactly the v2 set.
- Remove old v1 tests (`tests/classify.rs`, `tests/policy.rs`, `tests/draft.rs`, `tests/store.rs`) once replaced.
- Verify `Cargo.toml` has no unused v1 deps.
- Run full `cargo test` and fix warnings.

## Done when

- `cargo check` has no warnings about dead code from v1.
- Full test suite passes.

## Files owned

Old v1 source and test files, `src/lib.rs`, `Cargo.toml` cleanup.
