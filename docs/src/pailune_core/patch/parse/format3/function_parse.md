# `parse`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/parse/format3.rs:34`
- **Visibility:** `pub`

## Purpose

Reads the targets of a format-3 document. A document with a `targets` list gives one target per entry, and a single `target` with `intents` gives one target. The entry file is named by `file` or `target`.

## Parameters or fields

- `root`: the parsed JSON document.

## Returns

One `FieldPatch` per target.

## Errors

`PailuneError::Invalid` when a target has no file name.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
