# `Table`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/schema.rs:15`
- **Visibility:** `pub`

## Purpose

The layout of one game table: its class, its key size, how many records it has, and its fields in payload order.

## Parameters or fields

- `class`: the table's class name.
- `key_size`: the size of the record key in bytes.
- `records`: the record count the layout was derived from.
- `partial`: `true` when only the leading fields are known. The rest of each record is then left as it is.
- `fields`: the fields, in payload order.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
