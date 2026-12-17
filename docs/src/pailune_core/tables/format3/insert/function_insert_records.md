# `insert_records`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert.rs:23`
- **Visibility:** `pub`

## Purpose

Adds the records of a table's `new_record` intents, in order, before its other intents are resolved. Each record is a copy of its template with its field sets applied, and it is appended after the last record. A refused intent leaves the table as it was and is reported; the other intents still apply.

## Parameters or fields

- `table_file`: the table's file name, used to find its layout when a copy has field sets.
- `header`: the table header, or `None` when there is none.
- `body`: the table body.
- `intents`: the file's intents. Only `new_record` intents are used.

## Returns

An `Inserted` with the table after the inserts.

## Errors

Each refused intent adds one message to `failed`: no data table, no template record, a missing `new_key` or `new_name`, a field set that is refused, or an insert the table index refuses.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
