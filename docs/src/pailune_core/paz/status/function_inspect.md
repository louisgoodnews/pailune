# `inspect`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/status.rs:22`
- **Visibility:** `pub`

## Purpose

Reads `meta/0.paver`, `meta/0.papgt` and the group folders of an installed game and summarises them. Nothing is written. When `0.papgt` cannot be read, the result still carries the version and the error.

## Parameters or fields

- `game_dir`: the installed game folder.

## Returns

An `ArchiveStatus`. Cannot fail; problems are reported in `error`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
