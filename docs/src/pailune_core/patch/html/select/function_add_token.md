# `add_token`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/html/select.rs:17`
- **Visibility:** private

## Purpose

Stores an id (`#`) or a class (`.`) token of a compound selector.

## Signature

```rust
fn add_token(out: &mut Compound, c: char, value: String)
```
