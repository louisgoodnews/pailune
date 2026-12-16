# `number`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/format.rs:12`
- **Visibility:** `pub`

## Purpose

Reads a 1-, 2-, 4- or 8-byte field as a little-endian integer. The value is negative when the top bit is set and the field is more than one byte.

## Parameters or fields

- `bytes`: the field bytes.

## Returns

The integer, or `None` when the length is not 1, 2, 4 or 8.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
