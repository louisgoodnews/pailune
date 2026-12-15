# `draw_all`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/nodes.rs:16`
- **Visibility:** `pub(super)`

## Purpose

Draws every node in the graph.  Socket positions and pending edits are recorded in `frame`, to be applied by the caller once the pass is done.

## Signature

```rust
pub(super) fn draw_all(ui: &mut egui::Ui, painter: &egui::Painter, app: &mut PailuneApp, origin: Pos2, pointer_pos: Pos2, frame: &mut FrameState)
```
