# `encode_raw`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/codec.rs:10`
- **Visibility:** `pub`

## Purpose

Prepares a standard DDS file for the archive with all chunks stored raw. The 44 bytes at offsets 32..76 are zeroed and replaced by the four chunk sizes, and the format class is written at offset 124.

## Parameters or fields

- `data`: a standard DDS file.
- `format_class`: value written at offset 124 (the format class).

## Returns

The stored bytes and the chunk sizes `[m1, m2, m3, m4]`.

## Errors

The error from `info` when `data` is not a DDS file this module supports.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
