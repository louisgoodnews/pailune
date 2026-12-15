# `Packed`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/write/types.rs:6`
- **Visibility:** `pub`

## Purpose

One encoded file to place in a pack group.

## Parameters or fields

- `vpath`: lowercase virtual path, for example `ui/xml/gamemain/play/view.html`.
- `stored`: the bytes as they are stored in the `.paz`.
- `orig_size`: the size after decoding.
- `flags`: compression and encryption flags.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
