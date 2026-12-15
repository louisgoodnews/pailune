# `find_binary`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/asi_copy.rs:36`
- **Visibility:** private

## Purpose

The first built binary of an ASI project that exists, in the order the build tools write them.

## Signature

```rust
fn find_binary(project_dir: &Path, clean_name: &str) -> Option<PathBuf>
```
