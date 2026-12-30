"""Merge Wikidata CSV exports into data/notable_people.csv.

Usage: python data/tools/merge_notable.py <folder-with-csv-exports>
"""

import csv
import glob
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "notable_people.csv"


def clean(s: str) -> str:
    s = re.sub(r"\s*\([^)]*\)\s*$", "", s.strip())
    s = re.sub(r"\s+", " ", s).strip(" \"'.,;:")
    return s


def main() -> None:
    folder = Path(sys.argv[1]) if len(sys.argv) > 1 else ROOT / "_work"
    rows: dict[str, str] = {}
    sources = sorted(glob.glob(str(folder / "*.csv")))
    for path in sources:
        if Path(path).name == "notable_people.csv":
            continue
        with open(path, newline="", encoding="utf-8") as f:
            reader = csv.DictReader(f)
            if not reader.fieldnames or "name" not in reader.fieldnames:
                continue
            for r in reader:
                name = clean(r.get("name") or "")
                if len(name) < 2:
                    continue
                key = name.lower()
                aliases = [
                    a for a in (clean(x) for x in (r.get("aliases") or "").split("|"))
                    if a and a.lower() != key and len(a) >= 2
                ]
                existing = rows.get(key)
                if existing is None:
                    rows[key] = name + "\t" + "|".join(sorted(set(aliases), key=str.lower))
                else:
                    cur_name, cur_aliases = existing.split("\t", 1)
                    merged = set(x for x in cur_aliases.split("|") if x)
                    merged.update(aliases)
                    rows[key] = cur_name + "\t" + "|".join(sorted(merged, key=str.lower))

    with open(OUT, "w", newline="", encoding="utf-8") as f:
        w = csv.writer(f, lineterminator="\n")
        w.writerow(["name", "aliases"])
        for key in sorted(rows):
            name, aliases = rows[key].split("\t", 1)
            w.writerow([name, aliases])

    print(f"wrote {len(rows)} names to {OUT}")


if __name__ == "__main__":
    main()
