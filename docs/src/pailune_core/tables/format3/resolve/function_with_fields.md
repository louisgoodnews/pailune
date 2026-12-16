# `with_fields`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/resolve.rs:105`
- **Visibility:** `pub`

## Purpose

Adds the field intents of a format-3 patch to the patch's changes, resolved against the current table. A patch with no field intents is returned unchanged.

## Parameters or fields

- `p`: the file patch.
- `vpath`: the virtual path of the table.
- `header`: the table header bytes, or `None` when there is no data table.
- `data`: the table body bytes.

## Returns

The patch with the resolved changes added, and the messages for the intents that failed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
