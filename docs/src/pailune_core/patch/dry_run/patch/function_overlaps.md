# `overlaps`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/dry_run/patch.rs:68`
- **Visibility:** `pub(super)`

## Purpose

Whether the span `at..end` overlaps one of the spans already claimed.

## Signature

```rust
pub(super) fn overlaps(occupied: &[(usize, usize)], at: usize, end: usize) -> bool
```
