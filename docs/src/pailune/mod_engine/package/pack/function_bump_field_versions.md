# `bump_field_versions`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/mod_engine/package/pack.rs:13`
- **Visibility:** private

## Purpose

Writes the version into the `modinfo` object of every JSON file in a mod folder, except the mod's own `modinfo.json`. Files that cannot be read, parsed or rewritten are left as they are.

## Signature

```rust
fn bump_field_versions(dir: &Path, skip: &Path, version: &str)
```
