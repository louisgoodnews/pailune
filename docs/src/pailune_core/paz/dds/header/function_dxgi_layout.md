# `dxgi_layout`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/header.rs:39`
- **Visibility:** private

## Purpose

Maps a DXGI format number to its pixel layout. Returns the block size for block-compressed formats, or the bits per pixel for uncompressed ones, and `None` for a format not in the table.

## Parameters or fields

- `format`: the DXGI format number from the DX10 extension.

## Returns

`Some((block_bytes, bits_per_pixel))` with one side set, or `None` when the format is not listed.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
