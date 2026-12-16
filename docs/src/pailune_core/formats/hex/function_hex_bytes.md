# `hex_bytes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/hex.rs:12`
- **Visibility:** `pub`

## Purpose

Reads a hex byte string. Spaces and a leading `0x` are ignored.

## Parameters or fields

- `text`: the hex text, such as `0a 1F` or `0x0a1f`.

## Returns

The bytes.

## Errors

`PailuneError::Invalid` when the text has an odd number of digits or a character that is not hex.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
