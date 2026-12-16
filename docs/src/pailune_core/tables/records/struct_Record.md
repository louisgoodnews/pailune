# `Record`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/records.rs:9`
- **Visibility:** `pub`

## Purpose

One record of a table body: where it starts, its key and name, and where its payload lies.

## Parameters or fields

- `start`: byte offset of the record in the body.
- `key`: the record key, read little-endian into a `u64`.
- `name`: the record name, from the index or from the body.
- `payload`: byte offset of the payload in the body.
- `end`: byte offset where the record ends.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
