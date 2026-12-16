# `save_project`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/save.rs:14`
- **Visibility:** `pub`

## Purpose

Saves a visual graph as `graph.json` in its own project folder, never in the staging folder.

## Signature

```rust
pub fn save_project(project_dir: &Path, staging_root: &Path, graph: &Graph) -> Result<PathBuf>
```

## Returns

The path of the written `graph.json`.

## Notes

Fails when the project folder is inside the staging folder, when the folder cannot be created, or when the file cannot be written.
