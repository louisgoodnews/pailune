# `file_body`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/editor.rs:37`
- **Visibility:** private

## Purpose

Renders the open file: its status, summary, buttons and body, then stores the draft back.

## Signature

```rust
fn file_body(ui: &mut egui::Ui, id: egui::Id, path: &Path, entry: &ModEntry, game_dir: Option<&Path>, actions: &mut Vec<Action>)
```
