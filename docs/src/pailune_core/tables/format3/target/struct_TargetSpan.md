# `TargetSpan`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/target.rs:10`
- **Visibility:** `pub(super)`

## Purpose

One byte span that a field path selects inside a record payload.

## Parameters or fields

- `field`: the field the span belongs to.
- `start`, `end`: the span's byte range in the payload.
- `label`: a name for the span, used in the change.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
