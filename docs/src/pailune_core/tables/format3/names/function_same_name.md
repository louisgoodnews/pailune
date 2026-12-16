# `same_name`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/names.rs:5`
- **Visibility:** `pub(super)`

## Purpose

Compares two field names ignoring case and underscores, so that `_maxStackCount`, `maxStackCount` and `max_stack_count` are equal.

## Parameters or fields

- `a`, `b`: the names to compare.

## Returns

`true` when the normalised names are equal. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
