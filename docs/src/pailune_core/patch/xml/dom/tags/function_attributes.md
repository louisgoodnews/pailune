# `attributes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/tags.rs:33`
- **Visibility:** `pub(super)`

## Purpose

Reads the attributes of a start tag. Values may use either quote character, and an attribute without a value is skipped. Each attribute records its whole span, from the whitespace before its name to after its closing quote, and the span of its value.

## Parameters or fields

- `inner`: the start tag's text after the element name.
- `offset`: the position of `inner` in the file, so that the spans are file positions.

## Returns

The attributes in source order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
