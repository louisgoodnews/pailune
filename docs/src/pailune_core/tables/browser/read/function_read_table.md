# `read_table`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/read.rs:35`
- **Visibility:** `pub`

## Purpose

Reads one table from archive group 0008 and parses its records from the header and body.

## Parameters or fields

- `game_dir`: the installed game folder.
- `stem`: the table name.

## Returns

The parsed records and the raw body bytes they index into.

## Errors

The errors of `read_table_raw`, and the record parser's errors for a malformed header or body.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
