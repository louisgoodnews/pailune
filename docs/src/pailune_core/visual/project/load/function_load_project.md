# `load_project`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/load.rs:15`
- **Visibility:** `pub`

## Purpose

Reads the graph saved in a project folder back from its `graph.json`.

The folder is checked against `staging_root` first, so Open can never read a staged mod as a project.

## Signature

```rust
pub fn load_project(project_dir: &Path, staging_root: &Path) -> Result<Graph>
```

## Returns

The graph stored in `project_dir/graph.json`, equal to the graph that was saved.

## Notes

Fails with `PailuneError::Invalid` when the folder is inside `staging_root` or the file cannot be read, and with `PailuneError::Json` when it is not a valid graph.
