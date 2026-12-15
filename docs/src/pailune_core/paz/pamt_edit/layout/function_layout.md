# `layout`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt_edit/layout.rs:16`
- **Visibility:** `pub(super)`

## Purpose

Finds where each file record sits in a legacy-format group index, so that redirects can rewrite it in place. It also returns the archive count and the offset where the archive table ends.

## Parameters or fields

- `pamt`: the bytes of the `0.pamt` file.

## Returns

The archive count, the offset where the archive table ends, and a map from lowercase virtual path to the byte offset of its 20-byte file record.

## Errors

`PailuneError::Archive` when the index uses the current name-trie layout (which is not rewritten), the file table is out of bounds, or its size does not fit the records; reader errors when the index is truncated.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
