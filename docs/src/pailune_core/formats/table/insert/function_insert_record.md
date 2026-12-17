# `insert_record`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/insert.rs:21`
- **Visibility:** `pub`

## Purpose

Inserts one record into an installed-form table and returns the new header and body. Records after the insert point move by the record's length, and their ordinals count up by one. The new index row carries the record's name, offset and size, and the count grows by one.

## Parameters or fields

- `header`: the table header (index) bytes.
- `body`: the table body bytes.
- `record`: the record to insert.

## Returns

The new header and body. The result is parsed again, so a table that no longer reads is never returned.

## Errors

A legacy-form table, a position past the last record, a name or key that already exists, a key that does not fit the key size, keys wider than 8 bytes, or a count that does not fit the count width.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
