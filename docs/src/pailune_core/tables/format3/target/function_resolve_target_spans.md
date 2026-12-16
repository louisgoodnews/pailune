# `resolve_target_spans`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/target.rs:18`
- **Visibility:** `pub(super)`

## Purpose

Finds the byte spans that a field path selects inside one field's span. A plain name selects the field itself or one of its subfields, which are walked in order. A wildcard or index selector is handed to the list resolvers.

## Parameters or fields

- `field`: the field whose span is being searched.
- `span`: the field's byte range in the payload.
- `payload`: the record payload.
- `segments`: the rest of the field path.
- `label`: the name built so far, used in the change.

## Returns

The selected spans, or nothing selected when the path ends on the field itself with no segments left.

## Errors

A message string when a subfield cannot be skipped or is not found.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
