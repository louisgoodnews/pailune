# `variants`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/table_paths.rs:11`
- **Visibility:** `pub`

## Purpose

Returns the lower-case, forward-slash form of a path. When the path ends in one of the table extensions in `ALIASES`, its renamed alias is added after it.

## Parameters or fields

- `path`: the virtual path, as a mod wrote it.

## Returns

The path and, when it has one, its alias. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
