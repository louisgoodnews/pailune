# `parse_with`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/parse.rs:21`
- **Visibility:** private

## Purpose

Does the work of `parse` and `parse_html`. It scans for each `<`, skips comments and declarations, and reads each start tag into an element. A self-closing tag, or a void tag when `html` is set, is attached to its parent at once. Other start tags are pushed on a stack until their close tag. Elements still open at the end are closed at the end of the text.

## Parameters or fields

- `text`: the text to parse.
- `html`: `true` to treat void HTML elements as self-closing.

## Returns

The top-level elements in document order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
