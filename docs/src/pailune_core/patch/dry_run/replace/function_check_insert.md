# `check_insert`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/replace.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Verifies an insert at `at` of `len` bytes, and claims its span.

## Signature

```rust
pub(super) fn check_insert(at: usize, len: usize, target: &Target, occupied: &mut Vec<(usize, usize)>) -> DryRunStatus
```
