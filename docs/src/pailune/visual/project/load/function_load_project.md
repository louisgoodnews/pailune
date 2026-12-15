# `load_project`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/visual/project/load.rs:12`
- **Visibility:** `pub`

## Purpose

Reads the graph saved in a project folder back from its `graph.json`.

## Signature

```rust
pub fn load_project(project_dir: &Path) -> Result<Graph>
```

## Returns

The graph stored in `project_dir/graph.json`, equal to the graph that was saved.

## Notes

Fails with `PailuneError::Invalid` when the file cannot be read, and with `PailuneError::Json` when it is not a valid graph.
