# `write_changes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert_patch.rs:42`
- **Visibility:** private

## Purpose

Writes the replacement bytes of each change into the payload, at the change's offset.

## Parameters or fields

- `payload`: the payload to change.
- `changes`: the changes that `change` returned for one set.

## Returns

The payload with the bytes written.

## Errors

A change that does not replace bytes, that changes size, or that lies outside the payload.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
