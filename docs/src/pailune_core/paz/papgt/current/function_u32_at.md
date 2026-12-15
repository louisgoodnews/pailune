# `u32_at`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt/current.rs:18`
- **Visibility:** pub(super)

## Purpose

Reads a little-endian u32 at a position.

## Parameters or fields

- `data`: the file.
- `at`: the position.

## Returns

The value, or `None` when four bytes are not there.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Shared with the legacy checksum test in `papgt.rs`.
