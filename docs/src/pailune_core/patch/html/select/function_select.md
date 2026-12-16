# `select`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:92`
- **Visibility:** `pub`

## Purpose

Finds the elements that a CSS-lite selector names, such as `#menu li.active`. The result is in document order, with no duplicates.

## Parameters or fields

- `roots`: the root elements of the document.
- `selector`: the selector text; an empty selector names nothing.

## Returns

The matching elements. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
