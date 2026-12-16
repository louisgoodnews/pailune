# `parse_legacy`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/legacy.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Reads a legacy-form index, where the header tiles exactly by count and key size.

## Parameters or fields

- `header`: the index bytes.

## Returns

`Some(TableIndex)` when the header tiles exactly and its first offset is 0; otherwise `None`.

## Notes

None
