# `resolve_name`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/names.rs:38`
- **Visibility:** pub(crate)

## Purpose

Resolves the name at an offset in a block of the given format.

## Parameters or fields

- `block`: the trie block.
- `format`: the encoding, from detection.
- `offset`: node offset, or `0xFFFFFFFF` for no node.

## Returns

The full path of the node, the empty string for the no-node marker.

## Errors

Returns `PailuneError::Archive` when a node is out of range or the chain is too deep.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Both formats resolve to the same strings, so callers do not depend on the layout.
