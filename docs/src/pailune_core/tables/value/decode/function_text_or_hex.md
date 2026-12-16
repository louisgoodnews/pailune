# `text_or_hex`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/value/decode.rs:29`
- **Visibility:** private

## Purpose

The value of a field without a known meaning: its text when it is a length-prefixed string, else the hex of its bytes.

## Signature

```rust
fn text_or_hex(field: &Field, bytes: &[u8]) -> std::result::Result<Value, String>
```
