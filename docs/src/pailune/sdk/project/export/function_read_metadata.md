# `read_metadata`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/export.rs:67`
- **Visibility:** private

## Purpose

Reads the name, version, author and description from `modinfo.json`, or falls back to the folder name and defaults when the file is missing.

## Signature

```rust
fn read_metadata(project_dir: &Path) -> Result<(String, String, String, String)>
```
