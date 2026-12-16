# `set_stack_limit`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/compiler/stack.rs:39`
- **Visibility:** `pub(super)`

## Purpose

Sets the stack limit of the items a node is connected to, or of Arrow when none is.

## Signature

```rust
pub(super) fn set_stack_limit(graph: &Graph, node: &Node, max_stack: u64, out: &mut Collected)
```
