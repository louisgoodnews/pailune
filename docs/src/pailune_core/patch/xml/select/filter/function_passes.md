# `passes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/select/filter.rs:15`
- **Visibility:** private

## Purpose

Tests a predicate that is not a position. `@name='value'` (or with double quotes) requires the attribute to have that value, and `@name` requires only that the attribute is present. Other predicates, such as `text()` or `contains()`, match nothing rather than everything.

## Parameters or fields

- `element`: the element.
- `predicate`: the predicate text, without its brackets.

## Returns

`true` when the element passes.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
