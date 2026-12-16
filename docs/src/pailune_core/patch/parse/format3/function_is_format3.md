# `is_format3`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/parse/format3.rs:9`
- **Visibility:** `pub`

## Purpose

Whether a parsed JSON document is a format-3 mod: it declares `"format": 3`, or it has an `intents` or `targets` list.

## Parameters or fields

- `root`: the parsed JSON document.

## Returns

`true` for a format-3 document. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
