# `check_patch_data`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/patch.rs:28`
- **Visibility:** `pub`

## Purpose

Verifies one patch against the bytes of its game file, given in memory. Each format-3 intent is resolved and its spans must be inside the file and must not overlap an earlier one. Each format-2 change is then checked against its frame.

## Parameters or fields

- `patch`: the patch.
- `header`: the table header, or `None` for a file that is not a data table.
- `data`: the file bytes.
- `is_table`: whether the file is a data table.
- `source`: the game's tables, used to resolve format-3 intents (see `TableSource`).

## Returns

The status of each intent and change, and the rebase suggestions found. Cannot fail; failures are in the statuses.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
