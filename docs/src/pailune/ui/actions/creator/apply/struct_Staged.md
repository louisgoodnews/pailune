# `Staged`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/apply.rs:9`
- **Visibility:** `pub(super)`

## Purpose

A Creator graph compiled into staging and checked against the game folder, passed between the Apply steps.

## Parameters or fields

- `title`: the graph title, used in messages.
- `mod_name`: the staged folder and registry name.
- `check`: the dry run result, see [`Check`](../check/struct_Check.md).

## Example

_Illustrative only; built by `stage_and_check` on `PailuneApp`._

## Notes

Only the `creator_action` arms in `src/ui/actions/creator.rs` consume it. Mutating state stays in those arms because new code must not add `&mut self` methods.
