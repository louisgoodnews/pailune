# `check_intent`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/patch.rs:73`
- **Visibility:** private

## Purpose

Verifies one format-3 field intent, and claims the spans its changes occupy.

## Signature

```rust
fn check_intent(patch: &FilePatch, header: Option<&[u8]>, intent: &Intent, data: &[u8], occupied: &mut Vec<(usize, usize)>, source: &dyn TableSource) -> DryRunStatus
```
