# `redirect`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt_edit/redirect.rs:13`
- **Visibility:** `pub`

## Purpose

Writes a new group index that registers one more archive and points the records of redirected files into it. The new archive becomes the next `.paz` in the table, the redirected records are rewritten, and the index checksum is recomputed.

## Parameters or fields

- `pamt`: the bytes of the current `0.pamt`.
- `added`: the checksum and size of the new archive.
- `redirects`: lowercase virtual path to the new `Entry` for each file to redirect.

## Returns

The new index bytes, and the number of the added archive (its file is `<number>.paz`).

## Errors

`PailuneError::Archive` when a redirected path is not in this group, when there are too many archives for a `u16` index, or when the layout is not supported.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
