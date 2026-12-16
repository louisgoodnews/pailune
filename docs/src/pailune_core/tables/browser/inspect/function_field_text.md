# `field_text`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/browser/inspect.rs:10`
- **Visibility:** private

## Purpose

The text shown for one field's bytes: a string as it is, other values as JSON, and the hex when the bytes do not decode.

## Signature

```rust
fn field_text(field: &Field, bytes: &[u8]) -> String
```
