# `rewritten_index`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/header.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Rewrites a table's index for the size changes that one patch makes to the table body, so the header keeps pointing at the right records after an edit.

## Parameters or fields

- `header`: the table's index bytes, or `None` when the table ships without one.
- `body`: the table body as it is before any edit lands.
- `valid`: the resolved changes that will be applied.
- `is_table`: whether the target is a data table; only tables have indexes to rewrite.

## Returns

`Ok(None)` when no size changes or no index. `Ok(Some(bytes))` with the rewritten index. An `Err` carries the refusal message.

## Errors

Returns `Err` when the index cannot be rewritten against the body, so size-changing edits are refused rather than leaving a stale header.

## Notes

Shifts are computed from the changes in `valid`; the rewrite itself is `crate::patch::table::rewrite_index`. Called from `over::apply_over` before the body is spliced.
