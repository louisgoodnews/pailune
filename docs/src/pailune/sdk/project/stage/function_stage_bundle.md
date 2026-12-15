# `stage_bundle`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/stage.rs:9`
- **Visibility:** `pub(super)`

## Purpose

Copies the staged bundle into the Pailune staging folder for the mod.

## Signature

```rust
pub(super) fn stage_bundle(bundle_dir: &Path, mod_name: &str, staging_dir: &Path) -> Result<()>
```
