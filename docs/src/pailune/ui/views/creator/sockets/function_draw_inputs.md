# `draw_inputs`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/sockets.rs:11`
- **Visibility:** `pub(super)`

## Purpose

Draws the input sockets on the left edge of a node and records where each one is.  A click on an input socket completes the wire being dragged, if there is one.

## Signature

```rust
pub(super) fn draw_inputs(ui: &mut egui::Ui, painter: &egui::Painter, node: &Node, node_rect: Rect, pointer_pos: Pos2, connecting: Option<&(String, String, bool)>, frame: &mut FrameState)
```
