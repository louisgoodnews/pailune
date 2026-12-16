# `read_table_raw`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/read.rs:10`
- **Visibility:** `pub`

## Purpose

Reads the unparsed header and body bytes of one table from archive group 0008. The table is the `.staticinfoheader` and `.staticinfobody` pair named by its stem.

## Parameters or fields

- `game_dir`: the installed game folder.
- `stem`: the table name, such as `iteminfo`.

## Returns

`(header_bytes, body_bytes)`.

## Errors

`PailuneError::Invalid` when `0.pamt` cannot be read or either file is missing from it; extraction and index errors otherwise.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
