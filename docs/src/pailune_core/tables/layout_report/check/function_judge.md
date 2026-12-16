# `judge`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/layout_report/check.rs:12`
- **Visibility:** `pub(crate)`

## Purpose

The verdict of one layout against one installed table. It reuses `verify` (`src/tables/verify.rs`) and adds no matcher of its own, so the report cannot disagree with format-3 changes.

## Parameters or fields

- `table`: the shipped layout of the table.
- `header`: the table's index bytes (`.staticinfoheader`).
- `body`: the table's body bytes (`.staticinfobody`).

## Returns

`Verdict::Matches` only when `verify` accepts the table. Every other failure, including an unreadable index, is `Verdict::Mismatch` with the text of the error. This function never returns `Unreadable`; that verdict is for a table that could not be read.

## Errors

Not applicable: failures are returned as a `Verdict`, not as an error.

## Example

```rust
// Illustrative only: `judge` is called by `report` for each shipped layout.
let verdict = judge(table, &header, &body);
```

## Notes

A wrong `Matches` would let a stale layout pass, so the tests cover a truncated body and an unreadable index. See `src/tables/layout_report/tests/verdicts.rs`.
