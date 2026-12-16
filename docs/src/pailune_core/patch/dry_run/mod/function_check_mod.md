# `check_mod`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/mod.rs:40`
- **Visibility:** `pub`

## Purpose

Verifies a JSON mod against the game installation on disk, before Apply. Each patch's file is read from the table archive group 0008 when it is a data table, or from the game folder otherwise, and every change and intent is checked against those bytes. Files that cannot be found are reported as skipped.

## Parameters or fields

- `game_dir`: the installed game folder.
- `json_mod`: the parsed mod.
- `tables`: the game's data tables, as a `TableSource` (the UI passes `&GameTables`).

## Returns

A `ModDryRun` with the result of each patch, and the counts of checks that passed and failed. Cannot fail; problems are reported in the results.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
