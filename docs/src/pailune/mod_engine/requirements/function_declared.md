# `declared`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/mod_engine/requirements.rs:20`
- **Visibility:** `pub`

## Purpose

Lists the mods a mod says it needs, from the `requirements` array of its `modinfo.json`. Existing `modinfo.json` files without the key load unchanged, with an empty list.

## Signature

```rust
pub fn declared(mod_root: &Path) -> Vec<String>
```

## Parameters or fields

- `mod_root`: the mod's folder in staging.

## Returns

The trimmed names, in file order, without blank or non-string entries. Empty when the file is absent, unreadable, or has no array.

## Errors

Cannot fail. A file that is not valid JSON is logged as a warning and yields an empty list.

## Example

```rust
// Illustrative only: `modinfo.json` containing {"requirements": ["ASI Loader"]}
// yields ["ASI Loader"].
```

## Notes

Requirements are names of mods in the mod list. Version constraints and an enabled-state check are not part of this format yet. See [`missing`](function_missing.md).
