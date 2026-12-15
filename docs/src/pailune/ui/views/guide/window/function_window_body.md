# `window_body`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/guide/window.rs:42`
- **Visibility:** private

## Purpose

Renders the window contents: the page tabs, the active page, and the reopen checkbox.  Returns the page's actions and whether the reopen checkbox changed this frame.

## Signature

```rust
fn window_body(ui: &mut egui::Ui, app: &mut PailuneApp, facts: &Facts, show_at_start: &mut bool) -> (Vec<Action>, bool)
```
