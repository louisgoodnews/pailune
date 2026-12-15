# `IoContext`

- **Kind:** trait
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/error.rs:60`
- **Visibility:** `pub`

## Purpose

Attaches the offending path to an `io::Result`.

## Methods

- `at(self, path: &Path) -> Result<T>`: converts the error into `PailuneError::Io` carrying `path`.

## Notes

Implemented for `io::Result<T>` only. See [`PailuneError`](enum_PailuneError.md).
