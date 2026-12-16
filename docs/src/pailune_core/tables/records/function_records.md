# `records`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/records.rs:22`
- **Visibility:** `pub`

## Purpose

Splits a table body into its records, in body order. The installed form takes each record's name from the index, and its body record is `key | u32 ordinal | payload`. The legacy form reads the name from the body, after the key and a length prefix.

## Parameters or fields

- `header`: the table header bytes.
- `body`: the table body bytes.

## Returns

One `Record` per index row.

## Errors

`PailuneError::Invalid` when the index cannot be read, a record starts outside the table, or a legacy name runs past the end of its record.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
