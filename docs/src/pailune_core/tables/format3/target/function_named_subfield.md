# `named_subfield`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/target.rs:19`
- **Visibility:** private

## Purpose

The target inside the subfield named by the segment. The subfields are walked in order from `start`; the first one with the segment's name is resolved with the rest of the path.

## Signature

```rust
fn named_subfield<'a>(
```
