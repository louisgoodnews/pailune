# `Pamt`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/types.rs:26`
- **Visibility:** `pub`

## Purpose

A parsed group index: its checksum, its `.paz` list, and every file keyed by its lowercase, `/`-separated virtual path.

## Parameters or fields

- `crc`: the stored checksum of the index.
- `unknown`: the header field that the format does not yet explain.
- `pazs`: the archives of the group.
- `files`: virtual path to `FileRecord`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
