# `ENTRY_LEN`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt/current.rs:11`
- **Visibility:** private

## Purpose

Bytes per group entry; the same fields as the legacy layout.

## Parameters or fields

None.

## Returns

Not applicable.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

u8 optional flag, u16 language mask, u8 zero, u32 name offset, u32 PAMT checksum.
