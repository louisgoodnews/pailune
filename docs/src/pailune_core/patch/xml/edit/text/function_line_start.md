# `line_start`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/edit/text.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Returns the position where the line that a position is on starts. A byte order mark at the start of the first line stays before the returned position.

## Parameters or fields

- `text`: the text.
- `pos`: a position on the line.

## Returns

The start of the line.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
