# `archive_problem`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt_check.rs:14`
- **Visibility:** private

## Purpose

The problem with one archive of a group, if any: unreadable, the wrong size, or a bad checksum.

## Signature

```rust
fn archive_problem(path: &Path, index: u32, size: u32, paz_crc: u32) -> Option<String>
```
