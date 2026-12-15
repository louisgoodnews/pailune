# `dry_run_for`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/editor.rs:78`
- **Visibility:** private

## Purpose

Runs the dry run against the installed game files, when the text parsed and the game is found.

## Signature

```rust
fn dry_run_for(checked: &Result<JsonMod, String>, game_dir: Option<&Path>) -> Option<ModDryRun>
```
