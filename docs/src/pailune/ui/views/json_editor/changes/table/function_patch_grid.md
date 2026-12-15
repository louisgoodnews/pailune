# `patch_grid`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/changes/table.rs:28`
- **Visibility:** private

## Purpose

Renders one game file's grid: column headings, then its byte changes and its intents.

## Signature

```rust
fn patch_grid(ui: &mut egui::Ui, id: egui::Id, text: &mut String, p: usize, patch: &FilePatch, pdr: Option<&PatchDryRun>)
```
