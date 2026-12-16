# `close`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/tags.rs:85`
- **Visibility:** `pub(super)`

## Purpose

Closes the innermost open element: it records where its close tag starts and where the element ends, then attaches it to its parent, or to the top level when it has none.

## Parameters or fields

- `stack`: the open elements.
- `roots`: the top-level elements.
- `close_start`: the position of the close tag.
- `end`: the position after the close tag.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
