# `info`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/header.rs:53`
- **Visibility:** `pub`

## Purpose

Parses the parts of a DDS header that the codec needs. It checks the `DDS ` magic, reads the size, mip count and FourCC, and rejects cube maps and texture arrays. It then works out the header length and the pixel layout.

## Parameters or fields

- `data`: the bytes of a DDS file, or of its stored form.

## Returns

A `DdsInfo` describing the texture.

## Errors

`PailuneError::Archive` for a missing `DDS ` magic, a cube map, a texture array, or a pixel format that is not in the table.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
