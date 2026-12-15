# `PapgtFormat`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:23`
- **Visibility:** pub

## Purpose

Which on-disk layout a table was read from.

## Parameters or fields

- `Legacy`: 12-byte header with a checksum (games up to 2.3.2); the only layout written.
- `Current`: no checksum and no stored count; read only.

## Returns

Not returned directly; it is the `format` field of `Papgt`.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

`serialize` refuses a `Current` table, so a new-format index is never written in the old layout.
