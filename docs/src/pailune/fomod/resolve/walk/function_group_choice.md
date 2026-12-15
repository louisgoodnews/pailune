# `group_choice`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/fomod/resolve/walk.rs:46`
- **Visibility:** private

## Purpose

Picks the plugin indices of one group that count. The selection wins when it names a plugin of the group; otherwise the group's defaults apply. Required plugins are added and unusable ones dropped.

## Signature

```rust
fn group_choice(selection: Option<&Selection>, (si, gi): (usize, usize), step: &Step, group: &Group, flags: &Flags) -> Vec<usize>
```
