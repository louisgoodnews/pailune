# `stack_limit_intent`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/compiler/stack.rs:12`
- **Visibility:** private

## Purpose

Builds the stack limit intent for an item source, and the note that describes it.

## Signature

```rust
fn stack_limit_intent(item_name: &str, mode: &ItemMatchMode, limit: u64) -> (Intent, String)
```
