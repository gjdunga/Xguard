# Notable Person List data

`notable_people.csv` is the starter Notable Person List (see `docs/adr/0008-notable-person-list.md`).

## Source and license

Names and aliases come from Wikidata (https://www.wikidata.org), released under CC0. No scraping, no hand typing.

## Files

- `notable_people.rq` — the SPARQL queries. Each block is a separate query; run them one at a time at https://query.wikidata.org/ (Export → CSV). A combined query times out.
- `tools/merge_notable.py` — reads the exported CSV files, removes `(disambiguator)` suffixes, trims and deduplicates aliases, removes duplicate names, sorts by lowercased name, and writes `notable_people.csv`.
- `notable_people.csv` — the committed list. Format: UTF-8, header `name,aliases`, RFC 4180 quoting, aliases separated by `|`.

## Refresh steps

1. Open https://query.wikidata.org/ and run each query from `notable_people.rq`.
2. Export each result as CSV into a new empty folder.
3. Run `python data/tools/merge_notable.py <folder>` (writes `data/notable_people.csv`).
4. Check the diff, then commit.

Refresh about twice a year.

## Notes

- People need 50+ Wikipedia language links; organizations need 60+. This keeps the list to well-known names.
- Matching in the app uses whole words, case-insensitive, in the display name and handle. "Banks" matches "Tyra Banks", not "Banksy". Names of 2 characters or fewer are ignored.
