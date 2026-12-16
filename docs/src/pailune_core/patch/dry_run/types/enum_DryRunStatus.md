# `DryRunStatus`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/types.rs:5`
- **Visibility:** `pub`

## Purpose

The result of checking one change or intent against the game files.

## Parameters or fields

- `Verified`: the change checks out against the file.
- `Failed(String)`: the change does not check out, with the reason.
- `Skipped(String)`: the file could not be found or read, with the reason.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
