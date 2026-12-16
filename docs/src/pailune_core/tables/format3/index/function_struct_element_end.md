# `struct_element_end`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/index.rs:8`
- **Visibility:** private

## Purpose

The end of a struct list element that starts at `start`: its subfields follow each other.

## Signature

```rust
fn struct_element_end(field: &Field, payload: &[u8], start: usize) -> Result<usize, String>
```
