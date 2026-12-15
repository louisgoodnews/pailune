# `add_segment`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/write/names.rs:21`
- **Visibility:** private

## Purpose

Adds the path segment `segments[i]` to the folder trie, unless its path is already in `offsets`. The node stores its parent's offset and its own name fragment.

## Signature

```rust
fn add_segment(
```
