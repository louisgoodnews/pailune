# `check_replace`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/replace.rs:30`
- **Visibility:** `pub(super)`

## Purpose

Verifies a replace: the original bytes must match, and the span must not overlap.

## Signature

```rust
pub(super) fn check_replace(frame: &Frame, at: usize, (index, change): (usize, &Change), original: Option<&[u8]>, patched: &[u8], target: &Target, claims: &mut Claims) -> DryRunStatus
```
