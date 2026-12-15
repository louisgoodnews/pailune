# `full_name`

- **Kind:** function
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/paz/pamt/names.rs:20`
- **Visibility:** `pub(crate)`

## Purpose

Resolves a node of a legacy name trie by walking up its parent links and joining the fragments from the root down.

## Parameters or fields

- `block`: the name-trie block.
- `offset`: byte offset of the node to resolve.
- `depth`: the current recursion depth; the walk fails past 512 to stop cycles.

## Returns

The full name of the node. The `NONE` marker gives the empty string.

## Errors

`PailuneError::Archive` for a trie deeper than 512 levels (probably a cycle), and reader errors for a truncated block.

## Example

Not given. The Source line shows where the item is defined; the callers are the best usage reference.
