# `Check`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/check.rs:15`
- **Visibility:** `pub`

## Purpose

The result of checking a staged Creator mod: the merged dry run totals and one readable line per change.

## Parameters or fields

- `dry`: the merged `ModDryRun` (see `src/patch/dry_run/types.rs`) over every staged field file.
- `lines`: one line per change, `<file> · <label>: ok | refused (reason) | not checked (reason)`.

## Example

_Illustrative only; produced by [`check_staged`](function_check_staged.md)._

## Notes

The lines are the preview shown in the Apply confirmation.
