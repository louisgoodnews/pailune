# `set_drop_rate`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/compiler/drops.rs:12`
- **Visibility:** `pub(super)`

## Purpose

Sets the drop rate of the drop tables a node is connected to.

## Signature

```rust
pub(super) fn set_drop_rate(graph: &Graph, node: &Node, rate_percent: f64, out: &mut Collected)
```
