# `mod_table`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/mod_list/table.rs:13`
- **Visibility:** `pub(super)`

## Purpose

Renders the mod table for the mods whose name contains `needle`, and returns the actions its rows raised.  An empty `needle` matches every mod.

## Signature

```rust
pub(super) fn mod_table(ui: &mut egui::Ui, app: &PailuneApp, needle: &str) -> Vec<Action>
```
