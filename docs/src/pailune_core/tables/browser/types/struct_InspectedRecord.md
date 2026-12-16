# `InspectedRecord`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/types.rs:28`
- **Visibility:** `pub`

## Purpose

One record of a table, as the browser shows it: its key and name, its size, its decoded fields, and the whole payload in hex.

## Parameters or fields

- `key`, `name`: the record's identity.
- `payload_size`: the payload length in bytes.
- `fields`: the decoded fields; empty without a layout.
- `raw_hex`: the whole payload in hex.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
