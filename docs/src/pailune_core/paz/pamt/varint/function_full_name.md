# `full_name`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/varint.rs:62`
- **Visibility:** pub(super)

## Purpose

Joins the fragments from a node up to its root.

## Parameters or fields

- `block`: the trie block.
- `offset`: node position.

## Returns

The full name, with invalid UTF-8 replaced.

## Errors

Returns `PailuneError::Archive` for a node out of range or a chain longer than `MAX_CHAIN`.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Named like the legacy `full_name` in `names.rs`; the two are reached only through `resolve_name`.
