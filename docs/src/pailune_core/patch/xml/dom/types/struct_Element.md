# `Element`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/types.rs:16`
- **Visibility:** `pub`

## Purpose

An element of a parsed document, with its attributes, its children and its positions in the text. Edits use the positions to splice changes into the original text.

## Parameters or fields

- `name`: the tag name.
- `attrs`: the attributes in source order.
- `start`: the position of the `<` of the start tag.
- `tag_end`: the position after the `>` of the start tag.
- `close_start`: the position of the close tag, or `None` for `<a/>`.
- `end`: the position after the whole element.
- `children`: the child elements.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
