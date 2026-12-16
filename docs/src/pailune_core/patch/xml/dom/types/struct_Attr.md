# `Attr`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/types.rs:5`
- **Visibility:** `pub`

## Purpose

An attribute of an element, with its value and its positions in the text.

## Parameters or fields

- `name`, `value`: the attribute name, and its value without the quotes.
- `span`: from the whitespace before the name to after the closing quote.
- `value_span`: the value between the quotes.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
