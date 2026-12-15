# `copy_asi_files`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/asi_copy.rs:9`
- **Visibility:** `pub(super)`

## Purpose

Copies a copy of the built `.asi` binary (or a notice when it is not built) and the config.

## Signature

```rust
pub(super) fn copy_asi_files(project_dir: &Path, bundle_dir: &Path, mod_name: &str) -> Result<()>
```
