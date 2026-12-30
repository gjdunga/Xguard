# Notable Person List is a CSV in the repository

The starter Notable Person List lives in the GitHub repo, at `https://raw.githubusercontent.com/gjdunga/Xguard/main/data/notable_people.csv`. The address is editable in Settings. A refresh cycle setting (Daily, Weekly, Monthly, Never) controls how often XGuard re-downloads it. On failure the last good copy is kept; before any copy exists, XGuard makes a blank list.

CSV format: UTF-8, header `name,aliases`, aliases separated by `|`. Export writes the whole list; import merges and skips duplicates. New names from refresh are merged and user edits are kept. Submissions happen in a separate system that updates the repo; the app never uploads anything.
