# `scaffold_json`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/sdk/project/json.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Writes the files of a JSON project into its folder.

## Signature

```rust
pub(super) fn scaffold_json(project_dir: &Path, clean_name: &str, version_str: &str, author_str: &str, desc_str: &str, files_created: &mut Vec<String>) -> Result<()>
```
