# `FileRecord`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/types.rs:16`
- **Visibility:** `pub`

## Purpose

Where one file lives in the archives and how it is stored.

## Parameters or fields

- `paz_index`: the archive that holds the file.
- `offset`: byte offset of the stored data in that archive.
- `stored_size`: bytes stored.
- `orig_size`: the size after decoding.
- `flags`: compression and encryption flags.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
