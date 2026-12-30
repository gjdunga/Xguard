# Updates from GitHub releases and versioned schema migrations

Update check reads `https://api.github.com/repos/<repo>/releases/latest` on app start and from a "Check for updates" button (no background checks). The default repo is `gjdunga/Xguard` and is editable in Settings. If the tag is newer, the GUI shows release notes and a Download button. Each release ships a detached PGP signature; the app checks the file against a built-in copy of the public key before replacing the program, then asks to restart.

The database keeps a schema version in `PRAGMA user_version`. Pending migrations run in order in one transaction. Before any migration XGuard writes `xguard.db.bak`; on failure it restores the copy and shows an error. Settings has "Check database" (`PRAGMA integrity_check`) and "Repair" (reindex, drop broken review rows, never delete messages or rules without a prompt).
