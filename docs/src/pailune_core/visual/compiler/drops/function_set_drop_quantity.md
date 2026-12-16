# `set_drop_quantity`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/compiler/drops.rs:36`
- **Visibility:** `pub(super)`

## Purpose

Sets the minimum and maximum drop counts of the drop tables a node is connected to.

## Signature

```rust
pub(super) fn set_drop_quantity(graph: &Graph, node: &Node, amounts: (u64, u64), out: &mut Collected)
```
