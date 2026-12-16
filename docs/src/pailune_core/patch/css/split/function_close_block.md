# `close_block`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:89`
- **Visibility:** private

## Purpose

Handles a closing brace: when the outermost block closes, the rule is recorded.

## Signature

```rust
fn close_block(scan: &mut Scan, text: &str, i: usize)
```
