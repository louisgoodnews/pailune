# `read_varint`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/varint.rs:11`
- **Visibility:** private

## Purpose

Reads one LEB128 value (7 bits per byte, low bits first).

## Parameters or fields

- `block`: the bytes.
- `pos`: where the value starts.

## Returns

The value and the position after it, or `None` past the end or on overflow.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Returns `None` rather than an error so the exact check can reject a block without allocating.
