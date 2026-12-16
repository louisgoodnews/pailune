# `PatchDryRun`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/types.rs:24`
- **Visibility:** `pub`

## Purpose

The verification result for one game file of a mod.

## Parameters or fields

- `file_name`: the game file the patch targets.
- `file_found`: whether the file was found and read.
- `changes`: the status of each format-2 change.
- `intents`: the status of each format-3 intent.
- `rebases`: suggested new offsets, by change index.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
