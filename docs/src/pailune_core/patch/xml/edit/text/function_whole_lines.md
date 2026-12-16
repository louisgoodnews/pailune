# `whole_lines`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/edit/text.rs:20`
- **Visibility:** `pub(super)`

## Purpose

Widens a range to whole lines when no other text shares those lines. A range that shares a line with other text is returned unchanged.

## Parameters or fields

- `text`: the text.
- `start`, `end`: the range.

## Returns

The widened range, or the original range.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
