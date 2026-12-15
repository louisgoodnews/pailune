# `snapshot`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/build/source.rs:10`
- **Visibility:** `pub(super)`

## Purpose

Reads the vanilla `.bak` snapshot of a metadata file in the game's `meta` folder.

## Parameters or fields

- `info`: the Steam install information.
- `name`: the file name, such as `0.papgt`.

## Returns

The snapshot bytes.

## Errors

`PailuneError::Invalid` when no snapshot exists yet.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
