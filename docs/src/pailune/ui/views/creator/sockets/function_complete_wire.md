# `complete_wire`

- **Kind:** function
- **Crate:** `pailune`
- **Source:** `src/ui/views/creator/sockets.rs:78`
- **Visibility:** private

## Purpose

Completes a wire at an input socket, if a wire is being dragged from an output.  Any active wire is cleared either way, as in the original interaction.

## Signature

```rust
fn complete_wire(node_id: &str, socket_id: &str, connecting: Option<&(String, String, bool)>, frame: &mut FrameState)
```
