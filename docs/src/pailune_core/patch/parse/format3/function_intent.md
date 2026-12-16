# `intent`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/parse/format3.rs:17`
- **Visibility:** private

## Purpose

Reads one intent from its JSON object. The `key` may be a number or a numeric string, and `op` defaults to `set`. Missing fields are left empty.

## Parameters or fields

- `v`: the JSON object for the intent.

## Returns

The `Intent`. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
