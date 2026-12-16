# `declarations`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:74`
- **Visibility:** `pub(super)`

## Purpose

Reads the `name: value` declarations of a rule body in order. Parts without a colon, or with an empty name, are skipped.

## Parameters or fields

- `body`: the text between the braces of a rule.

## Returns

The declarations as `(name, value)` pairs, with the spaces trimmed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
