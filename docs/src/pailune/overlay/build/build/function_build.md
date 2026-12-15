# `build`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/build.rs:23`
- **Visibility:** `pub`

## Purpose

Builds the overlay from the mods' files, using the vanilla `0.papgt` and, when textures are packed, the vanilla `0.pathc`, both taken from their `.bak` snapshots. Writes the overlay into `out_dir`. The game directory is not touched.

## Parameters or fields

- `info`: the Steam install information.
- `input`: the collected mod files.
- `out_dir`: the folder to write the overlay into.

## Returns

The `OverlayPlan`: the links that deploy the overlay, and counts and notes about what was packed.

## Errors

Errors from reading the snapshots, loading the vanilla table, or writing the groups.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
