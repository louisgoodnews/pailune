# `decode`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/codec.rs:23`
- **Visibility:** `pub`

## Purpose

Rebuilds a standard DDS file from its stored partial form. Each leading mip chunk stored smaller than its raw size is LZ4-decompressed; the other chunks are copied raw. Any bytes after the chunks are appended unchanged.

## Parameters or fields

- `stored`: the stored partial DDS.
- `orig_size`: the byte length the rebuilt file must have.

## Returns

The standard DDS bytes, exactly `orig_size` long.

## Errors

`PailuneError::Archive` when the header is unsupported, a chunk is truncated, LZ4 decompression fails, or the rebuilt length differs from `orig_size`.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
