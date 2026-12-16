# `verify`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/verify.rs:10`
- **Visibility:** `pub`

## Purpose

Checks that a table's layout decodes every record of the installed body exactly. The index key size must match the layout first. Format-3 changes to a table are refused when this check fails, so that a layout is never applied to a game build it does not match.

## Parameters or fields

- `table`: the layout to check.
- `header`: the table header bytes.
- `body`: the table body bytes.

## Returns

`Ok(())` when every record fits the layout.

## Errors

`PailuneError::Invalid` when the index key size differs from the layout, or when any record does not fit it.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
