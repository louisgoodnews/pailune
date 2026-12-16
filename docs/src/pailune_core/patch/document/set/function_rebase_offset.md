# `rebase_offset`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/set.rs:47`
- **Visibility:** `pub`

## Purpose

Updates the relative offset of a format-2 change in a JSON mod document, and returns the document pretty-printed. The key that is updated is `relative_offset` when present, and `rel_offset` otherwise.

## Parameters or fields

- `text`: the document text; a byte order mark is ignored.
- `patch`: the index of the patch in the document.
- `change`: the index of the change in that patch.
- `new_offset`: the new relative offset.

## Returns

The updated document text.

## Errors

A message string when the document is not valid JSON or the change is no longer in the file.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
