# `HEADER_LEN`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt/current.rs:9`
- **Visibility:** private

## Purpose

Bytes before the first entry in the current layout: the leading 4-byte value.

## Parameters or fields

None.

## Returns

Not applicable.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

The value is kept as `unknown0` and never recomputed; it is not a checksum Pailune can verify.
