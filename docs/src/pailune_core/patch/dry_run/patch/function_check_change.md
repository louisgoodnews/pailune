# `check_change`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/patch.rs:121`
- **Visibility:** private

## Purpose

Verifies one format-2 change against its frame, and claims the span it occupies.

## Signature

```rust
fn check_change(frame: &Frame, index: usize, change: &Change, target: &Target, claims: &mut Claims) -> DryRunStatus
```
