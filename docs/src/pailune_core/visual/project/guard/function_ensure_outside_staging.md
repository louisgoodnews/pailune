# `ensure_outside_staging`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/guard.rs:11`
- **Visibility:** private

## Purpose

Refuses a project folder that is the staging folder or lies inside it, so saving a project cannot overwrite a staged mod.

## Signature

```rust
fn ensure_outside_staging(project_dir: &Path, staging_root: &Path) -> Result<()>
```

## Returns

Returns `Ok(())` when the project folder is outside the staging folder. Returns `PailuneError::Invalid` otherwise.

## Notes

Both paths are resolved with `canonicalize` first, so symlinks and `..` cannot hide an overlap. A path that does not exist yet is compared as written. Uses `resolve` below.

See [`function_resolve`](function_resolve.md).
