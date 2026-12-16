# `RebaseSuggestion`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/types.rs:16`
- **Visibility:** `pub`

## Purpose

A suggested new relative offset for a format-2 change whose original bytes have moved.

## Parameters or fields

- `entry_name`: the table record the change is anchored to.
- `old_offset`: the offset in the mod document.
- `new_offset`: the offset where the bytes were found.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
