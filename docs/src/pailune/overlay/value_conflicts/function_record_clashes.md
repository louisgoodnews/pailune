# `record_clashes`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/overlay/value_conflicts.rs:46`
- **Visibility:** private

## Purpose

Records the earlier mods whose changed spans overlap one changed span of a later mod. Each clash is keyed by the file, the earlier mod and the later mod, and holds the value it touches.

## Signature

```rust
fn record_clashes(found: &mut BTreeMap<(String, String, String), BTreeSet<String>>, used: &[(usize, usize, String)], vpath: &str, later: &str, target: &Target, span: (usize, usize, &str))
```
