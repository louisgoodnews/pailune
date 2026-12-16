# `apply_over`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/over.rs:12`
- **Visibility:** `pub`

## Purpose

Applies a patch to data that earlier mods may already have changed. A change whose original bytes match the unmodded reference also counts, so a later mod overrides an earlier one instead of failing. Changes are checked first, overlapping changes are refused, and the index is rewritten before any edit lands. Edits then apply from the highest offset down, so that size changes do not move offsets still to apply.

## Parameters or fields

- `data`: the file bytes, changed in place.
- `patch`: the patch to apply.
- `header`: the table header, for table files.
- `is_table`: whether the file is a data table.
- `allow_partial`: keep the valid changes when some fail.
- `reference`: the unmodded bytes of the same length, used to recognise an earlier mod's edits; ignored when its length differs.

## Returns

An `ApplyReport` with the counts of applied and already-applied changes, the failures, and the rewritten header if one was needed. When the report has failures and `allow_partial` is false, nothing is applied.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
