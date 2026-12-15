# `draw`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/grid.rs:9`
- **Visibility:** `pub(super)`

## Purpose

Draws faint grid lines across `rect`.  The lines are anchored to `origin`, the pan-adjusted canvas origin, so they move with the canvas when it is panned.

## Signature

```rust
pub(super) fn draw(painter: &egui::Painter, rect: Rect, origin: Pos2)
```
