# `resolve`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/guard.rs:25`
- **Visibility:** private

## Purpose

Returns the canonical form of a path when it exists, and the path as given otherwise.

## Signature

```rust
fn resolve(path: &Path) -> PathBuf
```

## Returns

The canonical path when `canonicalize` succeeds, otherwise an owned copy of `path`. Never fails.

## Notes

Used by `ensure_outside_staging` so that a folder that does not exist yet still compares lexically.
