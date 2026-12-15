# `copy_project_files`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/copy.rs:16`
- **Visibility:** `pub(super)`

## Purpose

Copies the files of a project into the bundle, by its type.

## Signature

```rust
pub(super) fn copy_project_files(project_dir: &Path, bundle_dir: &Path, mod_name: &str) -> Result<()>
```
