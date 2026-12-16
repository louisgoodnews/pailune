# `LayoutReport`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/layout_report/types.rs:45`
- **Visibility:** `pub(crate)`

## Purpose

Every shipped layout checked against one game installation.

## Parameters or fields

- `game_version`: the game version the layouts were derived from (`game_version` in the layouts file).
- `entries`: one `LayoutEntry` (`struct_LayoutEntry.md`) per shipped layout, in name order.

## Notes

The version tells a reader which game build the layouts were derived from; a mismatch is judged against the installed files, not against this version number.
