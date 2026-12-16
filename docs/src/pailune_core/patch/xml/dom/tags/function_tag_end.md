# `tag_end`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/tags.rs:13`
- **Visibility:** `pub(super)`

## Purpose

Finds the `>` that closes the tag starting at a position. A `>` inside a quoted attribute value does not count.

## Parameters or fields

- `text`: the text.
- `from`: the position of the tag's `<`.

## Returns

The position of the closing `>`, or the end of `text` when the tag is not closed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
