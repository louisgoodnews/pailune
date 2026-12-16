# `parse_segments`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/names.rs:31`
- **Visibility:** `pub(super)`

## Purpose

Splits a field path such as `items[*].name` into its segments. Empty parts are skipped. A part with brackets that do not hold `*` or a number gets the `None` selector.

## Parameters or fields

- `path`: the dotted field path.

## Returns

The segments in order. An empty path gives no segments.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
