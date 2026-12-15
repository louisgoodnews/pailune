# `mip_size`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/layout.rs:7`
- **Visibility:** `pub`

## Purpose

Raw size in bytes of one mip level. Each dimension is halved per level and never goes below 1. The size comes from 4×4 blocks for block-compressed formats and from bits per pixel otherwise.

## Parameters or fields

- `dds`: the texture's header info.
- `level`: mip level, 0 for the base image.

## Returns

The size in bytes, or 0 when the format has neither a block size nor bits per pixel.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
