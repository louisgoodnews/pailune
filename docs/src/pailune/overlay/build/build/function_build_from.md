# `build_from`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/build.rs:39`
- **Visibility:** `pub`

## Purpose

Builds the overlay like `build`, but from explicit vanilla `0.papgt` bytes. It applies the JSON and text patches to the vanilla files, packs the results, splits them into groups, registers the groups in a new `0.papgt`, and returns the links to deploy.

## Parameters or fields

- `info`: the Steam install information.
- `vanilla_bytes`: the vanilla `0.papgt` bytes.
- `vanilla_pathc`: the vanilla `0.pathc` bytes, or `None` when no textures are packed.
- `input`: the collected mod files.
- `out_dir`: the folder to write the overlay into.

## Returns

The `OverlayPlan`.

## Errors

Errors from loading the vanilla table, parsing or writing `0.pathc`, writing a group, or serialising `0.papgt`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
