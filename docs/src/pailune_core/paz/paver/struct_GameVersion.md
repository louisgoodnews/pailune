# `GameVersion`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/paver.rs:9`
- **Visibility:** `pub`

## Purpose

The installed game build, read from `0.paver`.

## Parameters or fields

- `major`, `minor`, `patch`: the version numbers.
- `checksum`: the verified `pa_hash` of the file body.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.

## Notes

Shown as `major.minor.patch` by its `Display` implementation.
