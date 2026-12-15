# `load_mod_document`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/document.rs:8`
- **Visibility:** `pub(super)`

## Purpose

Finds the mod's JSON file, or names a new one, and returns the path with its document.

## Signature

```rust
pub(super) fn load_mod_document(mod_dir: &Path, clean: &str) -> Result<(PathBuf, Value)>
```
