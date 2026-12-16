# `encode_list`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/value/encode.rs:8`
- **Visibility:** private

## Purpose

Bytes of a list field: a 4-byte count, then each item encoded as an element of the list's shape. An empty list is a count of zero.

## Signature

```rust
fn encode_list(field: &Field, items: &[Value]) -> std::result::Result<Vec<u8>, String>
```
