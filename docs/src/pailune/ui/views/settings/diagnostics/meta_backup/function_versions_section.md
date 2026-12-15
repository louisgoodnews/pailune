# `versions_section`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/settings/diagnostics/meta_backup.rs:62`
- **Visibility:** private

## Purpose

Lists the recorded in-place versions of the game index files, newest first, with a "Roll back…" button each. Pressing it asks for confirmation; the rollback itself runs only after the dialog is accepted.

## Parameters or fields

- `ui`: the egui region the rows are drawn into.
- `app`: the application state; `inplace_versions` is refreshed by `refresh_environment`, not per frame.

## Returns

The `Action::Ask(Confirm::RollBackInplace(number))` for the pressed button, or an empty list.

## Errors

None. Shows nothing when no version has been recorded. The base is not listed.

## Example

Illustrative only: the section appears under "Game metadata backup" in Settings › Diagnostics.

## Notes

- The confirmation text lives in `src/ui/views/confirm.rs`.
- Job: [rollback_inplace](../../../../../jobs/tasks/deploy/inplace_rollback/function_rollback_inplace.md).
