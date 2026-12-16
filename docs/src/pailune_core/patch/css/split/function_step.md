# `step`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:41`
- **Visibility:** private

## Purpose

Consumes the token at an index of a stylesheet and returns the index of the next one.

## Signature

```rust
fn step(scan: &mut Scan, text: &str, i: usize) -> usize
```
