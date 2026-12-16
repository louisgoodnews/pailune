# `DecodedField`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/types.rs:16`
- **Visibility:** `pub`

## Purpose

One field of an inspected record, with its decoded value.

## Parameters or fields

- `name`, `shape`, `meaning`: the field's name, layout shape and meaning from its layout.
- `offset`: byte offset of the field in the payload.
- `value`: the decoded value as text.
- `raw_hex`: the field's bytes in hex.
- `editable`: whether its layout is proven, so that a `set` may change it.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
