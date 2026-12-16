# `parse_installed`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/installed.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Reads an installed-form index that validates against its body.

## Parameters or fields

- `header`: the index bytes.
- `body`: the table body the index describes.

## Returns

`Some(TableIndex)` when exactly one count width and key size validate; otherwise `None`.

## Notes

None
