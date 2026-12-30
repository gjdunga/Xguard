# Settings and keys live in an encrypted SQLite database

All settings, X tokens, and AI Provider keys live in one SQLite database at `%APPDATA%/DunganSoft/XGuard/xguard.db`. The whole database is encrypted with SQLCipher (AES-256) through the `rusqlite` `bundled-sqlcipher` feature. No Windows Credential Manager, no TOML, no registry.

On first run XGuard makes a random 256-bit database key, saves it in a small file in the same folder locked with Windows DPAPI (`CryptProtectData`), and creates the database. An optional passphrase wraps the key with Argon2id. When a passphrase is set, the app will not start without it, and the Settings tab asks for it again before it opens. Settings has Set, Change, and Remove passphrase buttons and an "Export recovery key" button. "Delete all data" asks for confirmation twice with a large warning that data, the key, and logs are gone for good. The uninstaller removes the app data folder.

Ed25519 is not used for encryption: it is a signing algorithm. The PGP key signs commits and releases.

Considered Options: Windows Credential Manager (rejected by the user, and needs uninstall cleanup); plain registry (weak); TOML settings (rejected in favour of one database).
