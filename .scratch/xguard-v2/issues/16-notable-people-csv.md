# 16 — Build and keep the Notable Person List CSV from Wikidata

Status: ready-for-agent

Dependencies: 05.

## Goal

Produce and maintain `data/notable_people.csv` from Wikidata, without scraping and without license problems.

## Work

- `data/notable_people.rq`: the SPARQL query, in one file, two parts joined with UNION:
  - People: `wdt:P31 wd:Q5`, occupation in actor, politician, singer, musician, athlete, filmmaker, at least 40 Wikipedia language links (`wikibase:sitelinks`). Limit 3000.
  - Organizations: companies, nonprofits, government agencies (`wdt:P31/wdt:P279*`), at least 60 language links, not humans. Limit 1000.
  - English `rdfs:label` as `name`, English `skos:altLabel` joined with `|` as `aliases`.
- `data/README.md`: how to run the query at `https://query.wikidata.org/`, export as CSV, clean it, and commit. State the license (Wikidata, CC0).
- `data/notable_people.csv`: first version, from that query. UTF-8, header `name,aliases`, RFC 4180 quoting, no `(actor)` style disambiguators, aliases trimmed and deduplicated, rows sorted by lowercased name, blank aliases allowed, no duplicate names.
- A small check (test or script) that the committed CSV parses with the ticket 05 importer, has the right header, no empty names, and no duplicate names ignoring case.
- Refresh: run the query again twice a year and replace the file.
- Matching rule (also in ticket 05): match names on whole words in the display name and handle, case-insensitive, not substrings. For example "Banks" must match "Banks" or "Tyra Banks", not "Banksy". Ignore organization names of 2 characters or fewer.

## Done when

- The CSV exists, parses, passes the checks, and is committed.
- The query file and data README are committed.

## Files owned

`data/notable_people.rq`, `data/README.md`, `data/notable_people.csv`, `tests/notable_csv.rs`.
