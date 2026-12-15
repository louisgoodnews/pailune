# `current_target`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/data_browser/target.rs:16`
- **Visibility:** `pub(super)`

## Purpose

Returns the mod that edits are written to.  Prefers the explicit choice, then the mod selected in the mod list, then the first available mod. Returns an empty string when there are no mods.

## Signature

```rust
pub(super) fn current_target(app: &PailuneApp, available: &[String]) -> String
```
