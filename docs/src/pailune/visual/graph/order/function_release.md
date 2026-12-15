# `release`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/visual/graph/order.rs:87`
- **Visibility:** private

## Purpose

Counts one incoming edge of `id` as resolved, returning true once none remain.

## Signature

```rust
fn release(in_degrees: &mut HashMap<&str, usize>, id: &str) -> bool
```
