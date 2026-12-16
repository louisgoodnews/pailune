# `project_folder_name`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/visual/project/naming.rs:12`
- **Visibility:** `pub`

## Purpose

Turns a graph title into a folder name that is safe to create under the `projects` folder, so a title cannot add path separators or name the parent folder.

## Signature

```rust
pub fn project_folder_name(title: &str) -> String
```

## Parameters

- `title`: the graph's title, as shown in the Visual Creator.

## Returns

A folder name made of letters, digits, spaces, `.`, `-` and `_`. Every other character becomes `_`. Leading and trailing spaces and dots are trimmed, and an empty result becomes `untitled`. The result is never `.` or `..`.

## Errors

Cannot fail.

## Example

```rust
// Illustrative only.
assert_eq!(project_folder_name("Mod v1.0"), "Mod v1.0");
assert_eq!(project_folder_name("Hunting & Animal/Yields"), "Hunting _ Animal_Yields");
```

## Notes

Used by the Visual Creator's Save Project action, which writes to `projects/<name>/graph.json`. Two graphs with the same title share one folder, so the second save replaces the first. See [load_project](load/function_load_project.md) and [save_project](save/function_save_project.md).
