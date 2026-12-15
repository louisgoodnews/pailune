# `pack`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/textures.rs:15`
- **Visibility:** `pub`

## Purpose

Encodes a DDS texture with raw chunks and records its entry in the texture table. The format class comes from the texture it replaces when the table has one, and otherwise from the texture's format. The stored bytes are encrypted when the flags ask for it.

## Parameters or fields

- `vpath`: the virtual path of the texture.
- `data`: the DDS file.
- `vanilla_flags`: the flags of the vanilla file it replaces.
- `table`: the texture table, changed in place.

## Returns

The packed file.

## Errors

The DDS parse or encoding error, a template or table error, or an encryption error.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
