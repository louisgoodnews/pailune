# `list_tables`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/listing.rs:11`
- **Visibility:** `pub`

## Purpose

Lists the tables in the game's archive group 0008. A table is a `.staticinfobody` file under `gamedata/binarystaticinfo__/bin/`. Each entry records whether Pailune has a layout for the table and how many fields that layout verifies.

## Parameters or fields

- `game_dir`: the installed game folder.

## Returns

The summaries, sorted by table stem.

## Errors

`PailuneError::Invalid` when `0.pamt` cannot be read, and the parse error of the index when it is malformed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
