# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/paver.rs:20`
- **Visibility:** `pub`

## Purpose

Parses and verifies `0.paver`. The first three `u16` values are the major, minor and patch numbers. The last `u32` must equal `pa_hash` of every byte before it.

## Parameters or fields

- `data`: the bytes of `0.paver`.

## Returns

The `GameVersion`, with the checksum that was verified.

## Errors

`PailuneError::Archive` for a file shorter than 10 bytes or a checksum mismatch.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
