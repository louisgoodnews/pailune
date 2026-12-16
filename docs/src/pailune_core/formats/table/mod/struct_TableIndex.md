# `TableIndex`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/mod.rs:38`
- **Visibility:** `pub`

## Purpose

A parsed table index: its form, the key size, the record offsets in body order, and one row per record.

## Parameters or fields

- `form`: which index form was read.
- `key_size`: the size of each record key in bytes.
- `offsets`: the start of each record in the body, sorted.
- `rows`: one row per record, in the same order as `offsets`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
