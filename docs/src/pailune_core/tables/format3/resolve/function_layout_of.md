# `layout_of`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/resolve.rs:76`
- **Visibility:** `pub(super)`

## Purpose

Finds the verified layout of a table for this game build. The layout must decode every record of the body; otherwise the table has none for this build.

## Parameters or fields

- `table_file`: the table's file name.
- `header`: the table header.
- `body`: the table body.

## Returns

The layout, or the reason there is none.

## Errors

No layout is shipped for the table, or the layout does not match the table.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
