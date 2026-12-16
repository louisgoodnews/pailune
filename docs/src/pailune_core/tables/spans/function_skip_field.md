# `skip_field`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/spans.rs:42`
- **Visibility:** `pub`

## Purpose

Returns the end of one field value that starts at a position, following nested subfields for structs and lists of structs.

## Parameters or fields

- `field`: the field.
- `data`: the bytes.
- `at`: the start of the value.

## Returns

The end position, or `None` when the value does not fit the data.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
