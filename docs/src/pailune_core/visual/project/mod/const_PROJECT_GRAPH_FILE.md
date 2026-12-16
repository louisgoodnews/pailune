# `PROJECT_GRAPH_FILE`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/mod.rs:17`
- **Visibility:** `pub`

## Purpose

The file name of the graph inside a project folder.

## Signature

```rust
pub const PROJECT_GRAPH_FILE: &str = "graph.json";
```

## Returns

The string `"graph.json"`.

## Notes

Kept separate from the staged mod's `graph.json`, which is written by `save_to_staging`.
