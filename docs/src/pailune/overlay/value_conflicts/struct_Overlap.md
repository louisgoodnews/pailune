# `Overlap`

- **Kind:** struct
- **Crate:** `pailune`
- **Source:** `src/overlay/value_conflicts.rs:18`
- **Visibility:** `pub`

## Purpose

Two mods that change the same values of one game file.

## Parameters or fields

- `vpath`: the game file.
- `earlier`: the mod earlier in the load order, which is overridden.
- `later`: the mod later in the load order, which wins.
- `values`: the records, or change labels, that both change.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
