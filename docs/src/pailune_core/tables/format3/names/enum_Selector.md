# `Selector`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/names.rs:17`
- **Visibility:** `pub(super)`

## Purpose

Which elements of a list field a path segment selects, given by the brackets after its name.

## Parameters or fields

- `None`: no brackets; the segment names a field or subfield.
- `Wildcard`: `[*]`, every element.
- `Index(usize)`: `[n]`, element `n`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
