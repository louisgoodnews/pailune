# `check_staged`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/check.rs:21`
- **Visibility:** `pub`

## Purpose

Runs the existing JSON mod dry run on every staged `*.field.json` file, so Creator Apply uses the same checker as JSON mods.

## Parameters or fields

- `mod_dir`: the staged mod folder written by `save_to_staging`.
- `game_dir`: the configured game folder, read only.

## Returns

A [`Check`](struct_Check.md) with the merged totals and the preview lines.

## Errors

Returns an error when a staged field file cannot be read or does not parse as a JSON mod.

## Example

_Illustrative only: `let check = check_staged(&mod_dir, &game_dir)?;`_

## Notes

Reads only: staged files, and game archives or game files through `check_mod`. It never writes to the game folder.
