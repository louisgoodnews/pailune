# `refusal`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/check.rs:37`
- **Visibility:** `pub`

## Purpose

Lists every refused change so Apply can be blocked with a reason.

## Parameters or fields

- `dry`: the merged dry run result.

## Returns

`Some` with the count and the `file: reason` list of refused changes, or `None` when nothing is refused. Skipped checks do not count as refused.

## Example

_Illustrative only._

## Notes

Used by [`blocked`](../apply/function_blocked.md).
