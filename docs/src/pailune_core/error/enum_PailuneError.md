# `PailuneError`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/error.rs:8`
- **Visibility:** `pub`

## Purpose

Every failure Pailune can surface to the user.

## Variants

- `Io { path, source }`: a filesystem operation failed on a specific path.
- `Json(serde_json::Error)`: a JSON document could not be read or written.
- `TomlRead(toml::de::Error)`: the configuration file is malformed.
- `TomlWrite(toml::ser::Error)`: the configuration could not be serialised.
- `Db(rusqlite::Error)`: the SQLite database failed.
- `Archive(String)`: a mod archive could not be extracted.
- `Walk(walkdir::Error)`: directory traversal failed.
- `Http(ureq::Error)`: an HTTP request to Nexus Mods failed.
- `Invalid(String)`: a precondition was not met (bad input, missing game, ...).

## Notes

Zip, 7z and RAR errors convert into `Archive`. The bin re-exports this module as `crate::error`, so existing paths keep working.
