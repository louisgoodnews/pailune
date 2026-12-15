# `raw_chunk_sizes`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/layout.rs:23`
- **Visibility:** `pub`

## Purpose

Chunk sizes `m1..m4` for a texture whose chunks are all stored raw. Each chunk holds the raw size of its mip, and the entries past the chunk count are zero. A single-mip texture follows the vanilla layout `(raw0, raw0, 0, 0)`.

## Parameters or fields

- `dds`: the texture's header info.

## Returns

The four chunk sizes as `u32`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
