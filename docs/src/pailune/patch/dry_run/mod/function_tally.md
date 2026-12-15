# `tally`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/patch/dry_run/mod.rs:29`
- **Visibility:** private

## Purpose

Counts the verified and the failed statuses; skipped ones count as neither.

## Signature

```rust
fn tally<'a>(statuses: impl Iterator<Item = &'a DryRunStatus>) -> (usize, usize)
```
