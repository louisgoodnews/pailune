# `apply_text`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/patches/text.rs:14`
- **Visibility:** `pub`

## Purpose

Applies the CSS, XML and HTML patches in load order. Each patch is applied to the latest text of its target: the text an earlier patch produced, else the mod's own shipped file, else the vanilla file. A target that is not valid UTF-8 is not patched. A patch that changes nothing is noted as such.

## Parameters or fields

- `game_dir`: the game folder.
- `base`: the loaded vanilla table.
- `patches`: the `(mod name, target, file)` entries, in load order.
- `packed`: the mod-shipped files by virtual path.
- `files`: the patched files so far, updated in place.
- `notes`: the report, appended to in place.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
