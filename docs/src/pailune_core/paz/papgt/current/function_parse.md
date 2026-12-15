# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt/current.rs:49`
- **Visibility:** pub(super)

## Purpose

Parses the current layout, or returns `None` when the file does not have that shape.

## Parameters or fields

- `data`: the whole `0.papgt`.

## Returns

A `Papgt` with `format` set to `Current` and `unknown1` set to 0.

## Errors

Returns `None`, never an error, so the caller can report the legacy error for a file that fits neither layout.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Verified on the installed game: N = 39, string table 195 bytes, file 735 bytes (4 + 12N + 4 + 195 + 64).
