# `game_report`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/layout_report/check.rs:42`
- **Visibility:** `pub(crate)`

## Purpose

The layout report for the game installed in a folder. It is the read-only answer to "which table mods still apply after this game update?".

## Parameters or fields

- `game_dir`: the game folder. Each table is read from archive group `0008` through `read_table_raw` (`src/tables/browser/read.rs`).

## Returns

A `LayoutReport` (`types/struct_LayoutReport.md`). An empty or wrong folder gives every layout as `unreadable`.

## Errors

Not applicable: unreadable tables are reported as verdicts, not returned as errors.

## Example

```rust
// Illustrative only: the CLI and MCP `layout_report` call this with the configured game folder.
let report = game_report(&info.game_dir);
```

## Notes

Read-only: nothing is deployed or written. The MCP tool `layout_report` and the CLI command `layout-report` expose it.
