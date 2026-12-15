# `write_group`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/groups.rs:43`
- **Visibility:** `pub`

## Purpose

Writes one archive group into a folder: its `0.paz` and `0.pamt`, and a marker file that says Pailune owns it. The index is checked with the same checks as the game's own indexes before the marker is written.

## Parameters or fields

- `files`: the files of the group.
- `dir`: the folder to write into.

## Returns

The checksum of the written index.

## Errors

`PailuneError::Archive` when the index fails its check, and I/O errors for writes that fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
