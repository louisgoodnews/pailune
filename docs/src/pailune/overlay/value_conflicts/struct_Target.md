# `Target`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/overlay/value_conflicts.rs:29`
- **Visibility:** private

## Purpose

A game file as the patches see it: its body, its table index if it has one, and its records. Private to this module.

## Parameters or fields

- `body`: the body bytes.
- `header`: the index bytes, if any.
- `records`: the records parsed from the body with the index.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
