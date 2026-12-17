# `NewRecord`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/insert.rs:8`
- **Visibility:** `pub`

## Purpose

The record to insert into an installed-form table: where it goes in body order, and its key, name and payload.

## Parameters or fields

- `position`: the place in body order. The record count appends after the last record.
- `key`: the record key. It must fit the table's key size.
- `name`: the record name, which the index stores.
- `payload`: the bytes after the key and the ordinal.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
