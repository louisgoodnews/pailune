# `open_block`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:76`
- **Visibility:** private

## Purpose

Handles an opening brace: it opens a rule when no block is open.

## Signature

```rust
fn open_block(scan: &mut Scan, text: &str, i: usize)
```
