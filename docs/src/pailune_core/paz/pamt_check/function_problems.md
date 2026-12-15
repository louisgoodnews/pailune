# `problems`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt_check.rs:15`
- **Visibility:** `pub`

## Purpose

Checks a group index (`0.pamt`) against the invariants that the game's own indexes keep, and lists every problem found. The checks cover the index checksum, the archive files' size and checksum, folder and file name hashes, sort order, contiguous file ranges, 16-byte alignment of offsets, and file ranges that fit inside their archive.

## Parameters or fields

- `data`: the bytes of the `0.pamt` file.
- `dir`: the group folder that holds the `.paz` files.

## Returns

A list of human-readable problems. An empty list means the index is sound.

## Errors

`PailuneError::Archive` or a reader error when the index is truncated or a name cannot be resolved; these stop the check before the list is complete.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
