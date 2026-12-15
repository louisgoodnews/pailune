# `intent_rows`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/changes/table.rs:85`
- **Visibility:** private

## Purpose

Renders one row for each format-3 intent of the game file.

## Signature

```rust
fn intent_rows(ui: &mut egui::Ui, id: egui::Id, text: &mut String, p: usize, patch: &FilePatch, pdr: Option<&PatchDryRun>)
```
