# `matches`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:54`
- **Visibility:** private

## Purpose

Whether an element satisfies one compound selector. Tag names and attribute names are compared without regard to case.

## Parameters or fields

- `element`: the element.
- `c`: the compound selector.

## Returns

`true` when every part of the selector matches. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
