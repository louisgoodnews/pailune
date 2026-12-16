# `leading_ws`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:67`
- **Visibility:** private

## Purpose

Counts the bytes of leading whitespace. A byte order mark counts as whitespace, so it stays outside selectors.

## Parameters or fields

- `s`: the text.

## Returns

The number of leading bytes that are whitespace or a byte order mark.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
