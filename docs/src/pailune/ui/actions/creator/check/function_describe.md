# `describe`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/creator/check.rs:68`
- **Visibility:** private

## Purpose

Builds one preview line per change of a parsed mod, pairing each change with its check result.

## Parameters or fields

- `json`: the parsed mod.
- `dry`: the dry run of that mod, in the same patch order.

## Returns

The lines in order: byte changes first, then field intents, per patch.

## Example

_Illustrative only._
