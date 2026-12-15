# `decode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pac.rs:14`
- **Visibility:** `pub`

## Purpose

Turns a stored type-1 `.pac` mesh into the standard uncompressed mesh file. It reads the eight `(stored_size, orig_size)` pairs in the header, LZ4-decompresses each section whose stored size is smaller than its original size, copies the others, and rewrites each pair so that the stored size equals the original size.

## Parameters or fields

- `stored`: the stored bytes of the `.pac` file.
- `orig_size`: the byte length the decoded file must have.

## Returns

The standard `.pac` bytes, exactly `orig_size` long. When the stored length already equals `orig_size` the bytes are returned unchanged.

## Errors

`PailuneError::Archive` when the magic is not `PAR `, the header or a section is truncated, LZ4 fails, or the decoded length differs from `orig_size`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
