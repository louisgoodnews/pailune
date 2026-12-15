# `template`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/template.rs:9`
- **Visibility:** `pub`

## Purpose

Builds the 148-byte `0.pathc` template record from a stored header. The header is copied and padded to 148 bytes, and the reserved area at offsets 32..76 is zeroed. The format class is kept.

## Parameters or fields

- `stored_header`: the start of the stored DDS file. Only the first 148 bytes are used.

## Returns

The template record, always 148 bytes long.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
