# `MapEntry`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pathc/types.rs:8`
- **Visibility:** `pub`

## Purpose

One map entry of the texture table: a selector and the chunk sizes `m1..m4`.

## Parameters or fields

- `selector`: a direct selector (high half `0xFFFF`) or a collision range.
- `m`: the chunk sizes.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
