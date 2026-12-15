# `is_exact`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/varint.rs:50`
- **Visibility:** pub(super)

## Purpose

True when a block is exactly a chain of well-formed current-layout nodes.

## Parameters or fields

- `block`: the name or directory block.

## Returns

`true` when the nodes end exactly at the block end, every parent lies before its child and every fragment is UTF-8.

## Errors

Cannot fail.

## Example

Illustrative only. The behaviour is tested in `src/paz/pamt/tests/` and `src/paz/papgt/tests/layouts.rs`.

## Notes

Used by detection. A block that fails leaves the legacy reader in charge.
