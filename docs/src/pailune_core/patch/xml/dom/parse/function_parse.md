# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/parse.rs:11`
- **Visibility:** `pub`

## Purpose

Parses XML text into its top-level elements, with their attributes, children and source positions. Comments, CDATA sections, processing instructions and declarations are skipped. A `</>` closes the innermost element, and a named close tag closes up to its match.

## Parameters or fields

- `text`: the XML text.

## Returns

The top-level elements in document order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
