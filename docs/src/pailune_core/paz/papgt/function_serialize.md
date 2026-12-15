# `serialize`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:105`
- **Visibility:** `pub`

## Purpose

Writes the table in the legacy layout. It rebuilds the entry list and the string table, and recomputes the checksum.

## Parameters or fields

- `papgt`: the table to write.

## Returns

The bytes of the legacy `0.papgt` file.

## Errors

`PailuneError::Archive` when the table was read from the current layout (its trailer is not understood), or when there are more than 255 groups.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
