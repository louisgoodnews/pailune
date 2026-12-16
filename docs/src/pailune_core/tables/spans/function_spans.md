# `spans`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/spans.rs:66`
- **Visibility:** `pub`

## Purpose

Gives the byte span of every field of one record payload, by walking the layout's fields in order. A complete layout must account for every byte. A partial layout only needs its leading fields to fit.

## Parameters or fields

- `table`: the table layout.
- `payload`: the record payload.

## Returns

One `(start, end)` span per field, or `None` when the layout does not fit the payload.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
