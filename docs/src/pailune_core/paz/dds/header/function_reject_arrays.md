# `reject_arrays`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/dds/header.rs:53`
- **Visibility:** private

## Purpose

Refuses a DX10 texture array: only single textures are supported.

## Signature

```rust
fn reject_arrays(data: &[u8]) -> Result<()>
```
