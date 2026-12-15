# `parse_legacy`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:63`
- **Visibility:** private

## Purpose

Parses the legacy layout and verifies its checksum.

## Parameters or fields

- `data`: the whole `0.papgt`.

## Returns

The table, with `format` set to `Legacy`.

## Errors

`PailuneError::Archive` for a short file, a truncated table, a checksum mismatch or a name offset out of range.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Unchanged from before the current layout was added.
