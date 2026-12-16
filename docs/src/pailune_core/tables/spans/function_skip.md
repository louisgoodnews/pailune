# `skip`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/spans.rs:13`
- **Visibility:** `pub`

## Purpose

Returns the end of one value of the given shape that starts at a position. Fixed shapes take their size from the shape, strings and localised strings are length-prefixed, and lists are a count followed by their elements.

## Parameters or fields

- `shape`: the shape string, such as `fixed:4` or `list:str`.
- `data`: the bytes.
- `at`: the start of the value.

## Returns

The end position, or `None` when the shape is unknown or the value runs past the data.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
