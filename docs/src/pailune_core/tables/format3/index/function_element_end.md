# `element_end`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/index.rs:8`
- **Visibility:** private

## Purpose

The end of the list element that starts at `start`: a struct element, or a scalar of the list's shape.

## Signature

```rust
fn element_end(field: &Field, payload: &[u8], start: usize) -> Result<usize, String>
```
