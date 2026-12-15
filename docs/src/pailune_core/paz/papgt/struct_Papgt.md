# `Papgt`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:33`
- **Visibility:** `pub`

## Purpose

The whole pack group table. Unknown header fields are kept so that a read and a write give the same bytes.

## Parameters or fields

- `unknown0`, `unknown1`: header fields the format does not yet explain.
- `groups`: the registered pack groups, in file order.
- `format`: the layout the table was read from.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
