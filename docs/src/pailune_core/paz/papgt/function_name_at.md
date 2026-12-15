# `name_at`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:41`
- **Visibility:** private

## Purpose

Reads the NUL-terminated name at a byte offset of the string table.

## Parameters or fields

- `table`: the string table.
- `offset`: byte offset of the name.

## Returns

The name, decoded lossily as UTF-8.

## Errors

`PailuneError::Archive` when `offset` is past the end of the table.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
