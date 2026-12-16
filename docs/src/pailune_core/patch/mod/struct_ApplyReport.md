# `ApplyReport`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/mod.rs:33`
- **Visibility:** `pub`

## Purpose

The outcome of applying one file patch.

## Parameters or fields

- `applied`: the number of changes applied.
- `already`: the number whose bytes were already in the patched state.
- `failed`: the labels or offsets of the changes that could not be applied, each with its reason.
- `rewritten_header`: the updated table index, when a size change required one.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
