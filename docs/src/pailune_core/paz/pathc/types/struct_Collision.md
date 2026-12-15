# `Collision`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pathc/types.rs:15`
- **Visibility:** `pub`

## Purpose

One entry of a hash collision group. Several virtual paths can share a hash, so each collision entry also stores its full path.

## Parameters or fields

- `path_offset`: offset of the full path in the path blob.
- `record`: index of the template record.
- `m`: the chunk sizes.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
