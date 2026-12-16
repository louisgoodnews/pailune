# `decode_struct`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/value/decode.rs:8`
- **Visibility:** private

## Purpose

Decodes the subfields that follow each other from `pos` into `obj`, and returns the position after the last one decoded. A subfield that does not fit is skipped.

## Signature

```rust
fn decode_struct(
```
