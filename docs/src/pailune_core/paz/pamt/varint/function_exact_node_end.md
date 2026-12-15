# `exact_node_end`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/varint.rs:43`
- **Visibility:** private

## Purpose

Checks one node and returns the position after it.

## Parameters or fields

- `block`: the bytes.
- `pos`: node position.

## Returns

The next node position, or `None` when the node is malformed.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Split out of `is_exact` to keep the scan loop within the two-level nesting limit.
