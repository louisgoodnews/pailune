# `replace_verdict`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/verdict.rs:43`
- **Visibility:** private

## Purpose

The verdict for one replacement at a known offset: `Ok(true)` when the patched bytes are already there, `Ok(false)` when the original bytes are there or match the unmodded reference, and an error otherwise.

## Signature

```rust
fn replace_verdict(data: &[u8], reference: Option<&[u8]>, at: usize, original: Option<&[u8]>, patched: &[u8]) -> Result<bool, String>
```
