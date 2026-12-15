# `close_block`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/patch/css/split.rs:89`
- **Visibility:** private

## Purpose

Handles a closing brace: when the outermost block closes, the rule is recorded.

## Signature

```rust
fn close_block(scan: &mut Scan, text: &str, i: usize)
```
