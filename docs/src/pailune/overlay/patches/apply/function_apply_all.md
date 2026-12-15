# `apply_all`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/patches/apply.rs:19`
- **Visibility:** `pub`

## Purpose

Applies the JSON patches in load order and returns the patched files by virtual path, with one note per mod and file. Each change is checked against the bytes that earlier mods left, and against the unmodded bytes, so that a later mod can override an earlier one on the same bytes. When a table body changes, its index travels with it, because the game reads the body from the group that holds the index.

## Parameters or fields

- `game_dir`: the game folder.
- `base`: the loaded vanilla table.
- `mods`: the patch files, in load order.
- `packed`: the mod-shipped files by virtual path, used as the starting content when present.

## Returns

The patched files by virtual path, and the notes. Cannot fail; a patch that cannot be resolved or read adds a failed note.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
