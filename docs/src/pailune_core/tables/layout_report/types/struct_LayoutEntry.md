# `LayoutEntry`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/layout_report/types.rs:35`
- **Visibility:** `pub(crate)`

## Purpose

One shipped layout and its verdict against the installed game.

## Parameters or fields

- `table`: the table name without extension, as the key of `data/table-layouts.json`.
- `class`: the class name the layout was derived from.
- `verdict`: the [`Verdict`](enum_Verdict.md).

## Notes

Entries follow the name order of the layouts file, so the report is stable between runs.
