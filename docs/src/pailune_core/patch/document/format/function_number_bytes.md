# `number_bytes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/format.rs:28`
- **Visibility:** `pub`

## Purpose

Writes an integer as little-endian bytes of the given length. Negative values are written in two's complement.

## Parameters or fields

- `value`: the integer, signed or unsigned.
- `len`: the number of bytes; must be 1, 2, 4 or 8.

## Returns

The bytes, or `None` when the value does not fit the length or the length is not supported.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
