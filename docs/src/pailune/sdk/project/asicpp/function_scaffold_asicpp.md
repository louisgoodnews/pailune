# `scaffold_asicpp`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/asicpp.rs:14`
- **Visibility:** `pub(super)`

## Purpose

Writes the files of a C++ ASI project into its folder.

## Signature

```rust
pub(super) fn scaffold_asicpp(project_dir: &Path, clean_name: &str, version_str: &str, author_str: &str, desc_str: &str, files_created: &mut Vec<String>) -> Result<()>
```
