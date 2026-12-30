# 16 — Build and keep the Notable Person List CSV from Wikidata

Status: ready-for-agent

Dependencies: none (CSV is built; ticket 05 owns the CSV check test).

## Goal

Produce and maintain `data/notable_people.csv` from Wikidata, without scraping and without license problems.

## Done

- `data/notable_people.rq`: the SPARQL queries. Each block is a separate query (a combined query times out at Wikidata):
  - People: `wdt:P31 wd:Q5`, occupation in actor, politician, singer, musician, athlete, filmmaker, at least 50 Wikipedia language links (`wikibase:sitelinks`).
  - Organizations: companies, nonprofits, government agencies, at least 60 language links, not humans.
  - English `rdfs:label` as `name`, English `skos:altLabel` joined with `|` as `aliases`.
- `data/tools/merge_notable.py`: reads exported CSV files, removes `(disambiguator)` suffixes, trims and deduplicates aliases, removes duplicate names, sorts by lowercased name, writes `data/notable_people.csv`.
- `data/README.md`: source (Wikidata, CC0), file format, refresh steps (run each query, export CSV, run merge tool, commit).
- `data/notable_people.csv`: first version (5,731 names). UTF-8, header `name,aliases`, RFC 4180 quoting, blank aliases allowed, no duplicate names.

## Still to do (refresh, twice a year)

1. Re-run each query from `data/notable_people.rq` at https://query.wikidata.org/.
2. Export each result as CSV into a new empty folder.
3. Run `python data/tools/merge_notable.py <folder>`.
4. Check the diff and commit.

## Matching rule

Also in ticket 05: match names on whole words in the display name and handle, case-insensitive, not substrings. For example "Banks" must match "Banks" or "Tyra Banks", not "Banksy". Ignore names of 2 characters or fewer.

## Done when

- The CSV exists and is committed. [done]
- The query file, merge tool, and data README are committed. [done]
- Ticket 05 adds the CSV check test (`tests/notable_csv.rs`): parses with the importer, right header, no empty names, no duplicate names ignoring case.

## Files owned

`data/notable_people.rq`, `data/README.md`, `data/notable_people.csv`, `data/tools/merge_notable.py`.
