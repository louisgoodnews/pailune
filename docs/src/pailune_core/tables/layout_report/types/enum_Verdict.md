# `Verdict`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/layout_report/types.rs:5`
- **Visibility:** `pub(crate)`

## Purpose

Whether one shipped table layout still matches an installed table. The report shows it as a label and a reason.

## Parameters or fields

- `Matches`: the layout decodes every record of the installed table exactly.
- `Mismatch(String)`: the table was read, but the layout does not decode it. The string is the reason from `verify` (`src/tables/verify.rs`).
- `Unreadable(String)`: the table could not be read from the installed game. The string is the read error.

## Returns

`label()` gives `matches`, `mismatch` or `unreadable`. `reason()` gives `None` only for `Matches`.

## Notes

A mismatch disables format-3 changes to that table, so the report tells a user which table mods stop applying after a game patch. The report never deploys. See `game_report` (`check/function_game_report.md`).
