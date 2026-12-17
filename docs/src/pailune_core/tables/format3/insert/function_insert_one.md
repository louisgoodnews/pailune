# `insert_one`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert.rs:52`
- **Visibility:** private

## Purpose

Inserts the record of one `new_record` intent and returns the header and body after it.

## Parameters or fields

- `table_file`: the table's file name.
- `header`: the current header, or `None`.
- `body`: the current body.
- `i`: the intent.

## Returns

The header and body with the new record.

## Errors

The reasons given by `read_spec`, `find_template`, `patched_payload` and `insert_record`, each prefixed with the new record's name where the record is known.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
