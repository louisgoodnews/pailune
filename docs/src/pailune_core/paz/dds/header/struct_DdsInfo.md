# `DdsInfo`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/header.rs:13`
- **Visibility:** `pub`

## Purpose

The fields of a DDS header that the codec needs, plus the pixel layout of the texture's format.

## Parameters or fields

- `header_len`: bytes before the pixel data.
- `width`, `height`: size of the base mip in texels.
- `mips`: number of mip levels (at least 1).
- `block_bytes`: bytes per 4×4 block, for block-compressed formats.
- `bits_per_pixel`: bits per pixel, for uncompressed formats.
- `four_cc`: the FourCC code of a legacy format, or 0 when there is none.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
