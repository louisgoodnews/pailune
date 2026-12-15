# `change_rows`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/json_editor/changes/table.rs:55`
- **Visibility:** private

## Purpose

Renders one row for each byte change of the game file.

## Signature

```rust
fn change_rows(ui: &mut egui::Ui, id: egui::Id, text: &mut String, p: usize, patch: &FilePatch, pdr: Option<&PatchDryRun>)
```
