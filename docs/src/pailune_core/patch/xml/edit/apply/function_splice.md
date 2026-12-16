# `splice`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/edit/apply.rs:99`
- **Visibility:** `pub`

## Purpose

Applies a list of edits to a text. The edits are sorted by position and applied in order. An edit that starts before the end of the previous one is dropped, so that overlapping edits cannot corrupt the output.

## Parameters or fields

- `text`: the text to change.
- `edits`: the edits to apply.

## Returns

The changed text.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
