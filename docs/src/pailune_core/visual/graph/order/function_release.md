# `release`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/graph/order.rs:87`
- **Visibility:** private

## Purpose

Counts one incoming edge of `id` as resolved, returning true once none remain.

## Signature

```rust
fn release(in_degrees: &mut HashMap<&str, usize>, id: &str) -> bool
```
