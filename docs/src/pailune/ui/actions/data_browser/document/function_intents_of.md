# `intents_of`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/actions/data_browser/document.rs:44`
- **Visibility:** `pub(super)`

## Purpose

The `intents` list of the format-3 target for `game_file`, added when it is missing.

## Signature

```rust
pub(super) fn intents_of<'a>(doc: &'a mut Value, game_file: &str) -> Result<&'a mut Vec<Value>>
```
