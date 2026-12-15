# `GroupEntry`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/papgt.rs:12`
- **Visibility:** `pub`

## Purpose

One pack group registered in `meta/0.papgt`, such as the folder `0000`.

## Parameters or fields

- `is_optional`: the group may be absent on disk (optional voice or language packs).
- `lang_mask`: the language bits of the group.
- `name`: the group folder name.
- `pamt_crc`: must equal the checksum in the group's `0.pamt` header.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
