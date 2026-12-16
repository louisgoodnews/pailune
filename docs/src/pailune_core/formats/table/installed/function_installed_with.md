# `installed_with`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/installed.rs:21`
- **Visibility:** private

## Purpose

Reads an installed-form index with one count width and key size, and checks it against the body.

## Parameters or fields

- `header`: the index bytes.
- `body`: the table body.
- `cs`: count width in bytes.
- `ks`: key size in bytes.

## Returns

`Some(TableIndex)` when the header parses exactly, its records tile the body, and every record's key and ordinal match the body; otherwise `None`.

## Notes

None
