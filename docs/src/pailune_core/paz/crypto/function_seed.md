# `seed`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/crypto.rs:23`
- **Visibility:** `pub`

## Purpose

Derives the 32-bit seed for an archive path: the lowercase file name (the part after the last `/`) hashed with `pa_hash`.

## Parameters or fields

- `vpath`: slash-separated archive path.

## Returns

The seed as a `u32`. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
