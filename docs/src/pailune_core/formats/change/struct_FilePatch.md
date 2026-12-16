# `FilePatch`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/change.rs:38`
- **Visibility:** `pub`

## Purpose

All the changes that one JSON mod makes to one game file.

## Parameters or fields

- `game_file`: the virtual path, or the bare file name, as the mod author wrote it.
- `signature`: optional anchor bytes; offsets count from the end of their first match.
- `changes`: the byte changes.
- `fields`: format-3 field intents, resolved against the table when applied.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
