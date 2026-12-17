# `patched_payload`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert_patch.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Applies field sets to a copied record payload, in order. The sets are resolved by the same rules as `set` intents: each needs a verified layout, and each must keep the size of its field.

## Parameters or fields

- `layout`: the verified layout of the table, or the reason there is none.
- `name`: the new record's name, used in messages.
- `payload`: the copied payload.
- `patches`: the `(field, new)` sets.

## Returns

The payload with every set applied.

## Errors

No verified layout, a field that is unknown or not proven, a value that does not encode, or a set that would change the size of its field.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
