# `parse_html`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/parse.rs:16`
- **Visibility:** `pub`

## Purpose

Parses HTML text into its top-level elements, like `parse`, except that void elements such as `br` and `img` never take children.

## Parameters or fields

- `text`: the HTML text.

## Returns

The top-level elements in document order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
