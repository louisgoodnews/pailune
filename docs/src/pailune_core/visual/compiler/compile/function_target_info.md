# `target_info`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/compiler/compile.rs:48`
- **Visibility:** private

## Purpose

The title, author, version and description of a graph: from its mod target node when it has one, otherwise from the graph itself.

## Signature

```rust
fn target_info(graph: &Graph) -> (String, String, String, String)
```
