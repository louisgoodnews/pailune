# `Step`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/steps.rs:4`
- **Visibility:** `pub(super)`

## Purpose

One step of an XPath-like selection: whether it uses the descendant axis, its name test, and its predicates.

## Parameters or fields

- `descendant`: `true` when the step searches all descendants rather than children.
- `name`: the name test; `*` matches any element.
- `predicates`: the predicate texts in brackets.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
