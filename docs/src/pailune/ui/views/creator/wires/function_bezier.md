# `bezier`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/wires.rs:50`
- **Visibility:** private

## Purpose

Builds a cubic bezier from `p1` to `p2`.  The control points are pulled horizontally, so the wire leaves and enters its sockets sideways.

## Signature

```rust
fn bezier(p1: Pos2, p2: Pos2, stroke: Stroke) -> egui::epaint::CubicBezierShape
```
