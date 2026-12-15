# `Entry`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt_edit/types.rs:5`
- **Visibility:** `pub`

## Purpose

Where a redirected file's data now lives inside the added archive, and how it is stored.

## Parameters or fields

- `offset`: byte offset in the added archive.
- `stored_size`: bytes stored.
- `orig_size`: original size in bytes.
- `flags`: the entry's compression and encryption flags.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
