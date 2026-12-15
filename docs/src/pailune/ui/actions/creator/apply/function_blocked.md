# `blocked`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/apply.rs:30`
- **Visibility:** `pub(super)`

## Purpose

Returns the message that blocks Apply when any change is refused, naming the reasons.

## Parameters or fields

- `staged`: the staged mod whose dry run is checked.

## Returns

`Some` with `Apply blocked for '<title>': <n> refused: ...` when a change fails, otherwise `None`.

## Example

_Illustrative only; called in the Apply arms of `creator_action`._

## Notes

Delegates the reason text to [`refusal`](../check/function_refusal.md).
