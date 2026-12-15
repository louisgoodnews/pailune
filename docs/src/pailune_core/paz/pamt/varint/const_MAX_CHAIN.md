# `MAX_CHAIN`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/varint.rs:8`
- **Visibility:** private

## Purpose

Longest parent chain accepted when resolving a name.

## Parameters or fields

None.

## Returns

Not applicable.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Guards against corrupt tries that would loop; a real trie is far shallower.
