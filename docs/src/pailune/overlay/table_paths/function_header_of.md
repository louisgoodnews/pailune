# `header_of`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/table_paths.rs:23`
- **Visibility:** `pub`

## Purpose

Returns the index (header) file that belongs to a table body: `.pabgh` for `.pabgb`, and `.staticinfoheader` for `.staticinfobody`.

## Parameters or fields

- `vpath`: the virtual path.

## Returns

The index path, or `None` when the path is not a table body.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
