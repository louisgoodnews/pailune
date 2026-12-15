# `default_class`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/template.rs:18`
- **Visibility:** `pub`

## Purpose

Format class to stamp into a brand-new texture, chosen by its FourCC. DXT1 gets 12, DXT3 and DXT5 get 15, ATI1, ATI2, BC4U and BC5U get 4, and anything else gets 15.

## Parameters or fields

- `dds`: the texture's header info.

## Returns

The format class as a `u32`. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
