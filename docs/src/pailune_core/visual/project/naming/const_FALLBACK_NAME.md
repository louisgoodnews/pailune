# `FALLBACK_NAME`

- **Kind:** const
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/naming.rs:4`
- **Visibility:** private

## Purpose

The folder name used when a graph title has no characters that survive cleaning.

## Signature

```rust
const FALLBACK_NAME: &str = "untitled";
```

## Returns

The string `"untitled"`.

## Notes

Used only by [project_folder_name](function_project_folder_name.md). A blank title must still give a folder that can be created and reopened.
