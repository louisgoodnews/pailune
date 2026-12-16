# `table`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/tables/registry.rs:17`
- **Visibility:** `pub`

## Purpose

Finds the layout of a table by its file name. Accepts the name with the directory and any extension (`iteminfo.staticinfobody`, `iteminfo.pabgb`) or the bare stem `iteminfo`, compared in lowercase.

## Parameters or fields

- `name`: the table's file name or path.

## Returns

The layout, or `None` when no shipped layout has that stem. Cannot fail.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
