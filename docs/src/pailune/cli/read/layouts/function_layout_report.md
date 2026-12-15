# `layout_report`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/cli/read/layouts.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Runs the layout report for the command line and MCP and returns it as text for people and data for programs. Read-only.

## Parameters or fields

- `config`: the configured game folder is resolved from it.

## Returns

A `Report` (`src/cli/ops.rs`) whose text has one line per layout (`matches`, `mismatch` or `unreadable`) and whose data has `game_version` and `layouts`.

## Errors

Not applicable: an unreadable table is a line of the report.

## Example

```text
layouts derived from game 2.3.2
matches     wantedinfo
mismatch    iteminfo: the layout of ... does not match this game build ...
```

## Notes

Exposed as the `layout-report` CLI command and the `layout_report` MCP tool. Both are read-only.
