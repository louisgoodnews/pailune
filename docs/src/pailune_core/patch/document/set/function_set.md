# `set`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/document/set.rs:9`
- **Visibility:** `pub`

## Purpose

Sets the value of one slot in a JSON mod document and returns the document pretty-printed. A byte change takes its new bytes from the first of the keys `patched`, `new` and `bytes` that is set. A field intent sets its `new` value.

## Parameters or fields

- `text`: the document text; a byte order mark is ignored.
- `slot`: the change or intent to update.
- `value`: the new value.

## Returns

The updated document text.

## Errors

A message string when the document is not valid JSON or the change or intent is no longer in the file.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
