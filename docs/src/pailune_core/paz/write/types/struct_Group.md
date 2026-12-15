# `Group`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/write/types.rs:16`
- **Visibility:** `pub`

## Purpose

The finished files of a pack group, ready to write to disk.

## Parameters or fields

- `paz`: the bytes of the `.paz` archive.
- `pamt`: the bytes of the `0.pamt` index.
- `pamt_crc`: the checksum of the index body, registered in `0.papgt`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
