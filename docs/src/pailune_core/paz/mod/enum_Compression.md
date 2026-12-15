# `Compression`

- **Kind:** enum
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/mod.rs:29`
- **Visibility:** `pub`

## Purpose

How an archive entry is compressed, taken from bits 0–3 of its flags.

## Parameters or fields

- `None`: stored as is.
- `DdsPartial`: DDS or `.pac` with per-mip LZ4 chunks. Most `.pac` meshes are stored uncompressed under this value.
- `Lz4`: one LZ4 block.
- `Unknown(u8)`: a value the format documentation has never observed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
