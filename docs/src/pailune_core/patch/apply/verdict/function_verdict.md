# `verdict`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/apply/verdict.rs:8`
- **Visibility:** `pub(super)`

## Purpose

The verdict on one change of a file patch: `Ok(true)` when the change is already applied, `Ok(false)` when it still applies, and an error with the reason when it cannot apply.

## Signature

```rust
fn verdict(frame: &Frame, data: &[u8], reference: Option<&[u8]>, header: Option<&[u8]>, is_table: bool, change: &Change, at: Option<usize>) -> Result<bool, String>
```
