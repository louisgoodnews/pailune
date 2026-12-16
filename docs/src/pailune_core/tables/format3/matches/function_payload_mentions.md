# `payload_mentions`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/format3/matches.rs:105`
- **Visibility:** private

## Purpose

Whether the payload holds one of the expected integers, as a 4- or 8-byte little-endian value. The expected value is one integer, or an array of them.

## Signature

```rust
fn payload_mentions(payload: &[u8], expected: &Value) -> bool
```
