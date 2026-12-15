# `version_row`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/settings/diagnostics/meta_backup.rs:77`
- **Visibility:** private

## Purpose

Draws one in-place version line ("#N · label") with its "Roll back…" button, and reports whether that button was clicked. Split out of `versions_section` so each function nests at most two control blocks.

## Parameters or fields

- `ui`: the egui region the line is drawn into.
- `m`: the recorded version manifest (`crate::inplace::store::Manifest`).

## Returns

`true` when the "Roll back…" button was clicked this frame, `false` otherwise.

## Errors

None.

## Example

Illustrative only: one row per version under "In-place versions" in Settings › Diagnostics.

## Notes

- Called by [versions_section](function_versions_section.md) for each version, newest first.
