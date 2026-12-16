# `comment`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:64`
- **Visibility:** private

## Purpose

Skips the comment that starts at an index, keeping it in the gap text when outside rules. Returns the index after the comment.

## Signature

```rust
fn comment(scan: &mut Scan, text: &str, i: usize) -> usize
```
