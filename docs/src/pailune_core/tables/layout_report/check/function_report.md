# `report`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/layout_report/check.rs:21`
- **Visibility:** `pub(crate)`

## Purpose

The report over every shipped layout. Reading the tables is injected, so the report can be tested without a game install.

## Parameters or fields

- `source`: gives the header and body of a table by its name. A table it cannot supply is reported as unreadable.

## Returns

A `LayoutReport` (`types/struct_LayoutReport.md`) with one entry per layout, in name order, and the game version of the layouts.

## Errors

Not applicable: a table that cannot be read becomes `Verdict::Unreadable`, so the report always lists every layout.

## Example

```rust
// Illustrative only: the test passes a closure that serves one table.
let report = report(|stem| Ok((header.clone(), body.clone())));
```

## Notes

Only `source` touches the game files, and the function writes nothing.
