# `Scan`

- **Kind:** struct
- **Crate:** `pailune-core`
- **Source:** `crates/core/src/patch/css/split.rs:32`
- **Visibility:** private

## Purpose

The state of `split`: the text between rules, the rules found, the brace depth, the start of the current run of text, and the index of the open brace of the current rule.

## Fields

- `gaps`: the text between rules, one entry per gap.
- `rules`: the top-level rules found so far.
- `depth`: how many blocks are open.
- `start`: where the current run of text starts.
- `open`: the index of the `{` of the current rule.
