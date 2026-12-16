# `inspect_record`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/inspect.rs:8`
- **Visibility:** `pub`

## Purpose

Decodes the fields of one record for the table browser. When the table has a layout and its field spans fit the payload, each field is decoded to a value and returned with its offset, shape, meaning, raw hex and editability. Without a usable layout, the record is returned with no fields. The raw hex of the whole payload is always included.

## Parameters or fields

- `stem`: the table name, used to find its layout.
- `record`: the record's key, name and byte range in the body.
- `body`: the body bytes of the table.

## Returns

An `InspectedRecord`. Cannot fail; undecodable fields fall back to their hex.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
