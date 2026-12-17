# `key_bytes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/formats/table/insert.rs:110`
- **Visibility:** private

## Purpose

Writes a record key as its little-endian bytes, at the table's key size.

## Parameters or fields

- `key`: the key value.
- `ks`: the key size in bytes.

## Returns

The key bytes, `ks` long.

## Errors

A key size above 8 bytes, and a key value that does not fit in `ks` bytes.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
