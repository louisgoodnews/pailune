# `close_depth`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/xml/dom/parse.rs:22`
- **Visibility:** private

## Purpose

How many open elements a close tag closes: `</>` (an empty name) closes the innermost one, a named close tag closes up to its match, and none is closed when nothing matches.

## Signature

```rust
fn close_depth(stack: &[Element], name: &str) -> usize
```
