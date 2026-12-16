# `parse_index`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/mod.rs:112`
- **Visibility:** `pub`

## Purpose

Reads the index of a game data table. The installed form is tried first, and used only when it tiles the body exactly and each record's key and ordinal match. Otherwise the legacy form is read.

## Parameters or fields

- `header`: the table's index bytes.
- `body`: the table's body bytes.

## Returns

The parsed index, or `None` when neither form is valid or an ambiguous header allows more than one reading.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
