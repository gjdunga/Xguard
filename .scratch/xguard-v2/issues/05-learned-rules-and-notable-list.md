# 05 — Learned Rules and Notable Person List

Status: ready-for-agent

Dependencies: 02, 03, 04.

## Goal

Learn rules from AI scores and manage the Notable Person List CSV.

## Work

`src/scoring/clean.rs`:

- `clean_text(text) -> String`: lowercase, remove `@mentions`, remove URLs, remove punctuation, collapse spaces, keep words and numbers, trim.

`src/scoring/learned.rs`:

- `LearnedRule { cleaned_text, score: ScamScore, hits: u32, updated_at }`.
- Store in `rules` table (schema owned by 02; coordinate column names, or add your own table via migration helper if 02 is done — edit `src/store/schema.rs` only after 02 lands, or add a migration step file `src/store/migrations/0002_learned.rs` style agreed with 02).
- `learn_from_ai(store, text, score)` inserts or updates the rule for the cleaned text to the newest score.
- `lookup(store, text) -> Option<ScamScore>` exact match on cleaned text.
- `seed_builtin_rules(store)` on first run if empty (from 04's keyword rules), marked source Builtin.

`src/scoring/notable.rs`:

- `NotablePerson { name, aliases: Vec<String> }`. Match on whole words, case-insensitive, in the display name and handle. Not substrings: "Banks" matches "Tyra Banks" but not "Banksy". Ignore names of 2 characters or fewer.
- Starter data comes from Wikidata; see ticket 16 for `data/notable_people.csv` and the SPARQL query.
- CSV import/export: UTF-8, header `name,aliases`, aliases joined by `|`. Import merges: new names added, existing updated by name, duplicates skipped. Export writes full list.
- Starter list fetch: `ListSource` trait `fetch(&self, url) -> Result<String, String>`; real impl uses ureq GET on the raw GitHub URL from settings (default `https://raw.githubusercontent.com/gjdunga/Xguard/main/data/notable_people.csv`). On failure keep last good copy in DB; if none exists, create an empty list. Refresh cycle setting (Daily/Weekly/Monthly/Never) checked against `last_refreshed_at` in settings using injected clock trait.
- `data/notable_people.csv`: small starter file with common generic aliases like `official`, `support` are NOT names — include a few real public figure entries only as placeholders clearly marked? Keep it a valid empty-header CSV plus 2-3 known names (e.g. "Elon Musk", "Taylor Swift") as starters.

## Done when

- Tests: clean_text cases; learned rule create/update newest wins; lookup matches cleaned text; CSV import/export round-trip with aliases; duplicates skipped; refresh success updates list; refresh failure keeps old list; first-run failure creates blank list; Nothing uploaded anywhere.
- `cargo test` passes for `tests/learned.rs` and `tests/notable.rs`.

## Files owned

`src/scoring/clean.rs`, `src/scoring/learned.rs`, `src/scoring/notable.rs`, `data/notable_people.csv`, `tests/learned.rs`, `tests/notable.rs`.
