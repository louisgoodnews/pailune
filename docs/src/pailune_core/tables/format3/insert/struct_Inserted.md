# `Inserted`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/insert.rs:13`
- **Visibility:** `pub`

## Purpose

A table after its `new_record` intents: the header and body that result, how many records were added, and the reason each refused intent failed.

## Parameters or fields

- `header`: the header after the inserts, or `None` when the table has none.
- `body`: the body after the inserts.
- `count`: how many records were added.
- `failed`: one message for each refused intent.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
