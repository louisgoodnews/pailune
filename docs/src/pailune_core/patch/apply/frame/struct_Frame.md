# `Frame`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/frame.rs:31`
- **Visibility:** `pub(crate)`

## Purpose

Where a patch's changes start in a file. Offsets in a change are relative to the end of the patch's signature, and entry anchors resolve through the table index.

## Parameters or fields

- `base`: the offset where the signature ends, or 0 when the patch has no signature.
- `anchors`: the start of each table record by name, or `None` when the file is not a table with a readable index.

## Returns

Built by `of`, which returns `None` when the signature is not in the file.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
