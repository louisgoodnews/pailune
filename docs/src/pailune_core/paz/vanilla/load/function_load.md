# `load`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/vanilla/load.rs:22`
- **Visibility:** `pub`

## Purpose

Parses the vanilla table and checks each present group's index against the checksum the table records. Only a table that passes is safe to build on. It then records the flags and location of every wanted file and counts the flags used for each extension. The first group in table order wins, as in the game. Optional groups that are missing on disk are skipped.

## Parameters or fields

- `game_dir`: the installed game folder.
- `papgt_bytes`: the bytes of `0.papgt`.
- `wanted`: the virtual paths and file names the build needs.

## Returns

A `Vanilla` with the parsed table, the located files, the flags of the wanted files, and the most common flags per extension.

## Errors

`PailuneError::Invalid` when a group index checksum does not match the table (the game was probably updated), and I/O or parse errors for unreadable or malformed indexes.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
