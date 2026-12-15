# `decode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/varint.rs:29`
- **Visibility:** private

## Purpose

Decodes the node at a position: parent, fragment and the next position.

## Parameters or fields

- `block`: the bytes.
- `start`: node position.

## Returns

`(parent, fragment, next)`; the parent is `None` for a root (delta 0).

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

The parent is `start - delta`, so a parent always lies before its child.
