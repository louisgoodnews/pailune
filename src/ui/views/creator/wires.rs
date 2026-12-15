//! Bezier wires between sockets on the Visual Creator canvas.

use crate::ui::PailuneApp;
use eframe::egui::{self, Color32, Pos2, Stroke, Vec2};
use std::collections::HashMap;

/// Socket screen positions, keyed by (node id, socket id).
type SocketMap = HashMap<(String, String), Pos2>;

/// Draws a committed wire for every connection whose two sockets are on screen.
pub(super) fn draw_connections(
    painter: &egui::Painter,
    app: &PailuneApp,
    outputs: &SocketMap,
    inputs: &SocketMap,
) {
    for conn in &app.creator.graph.connections {
        let p1 = outputs.get(&(conn.from_node.clone(), conn.from_socket.clone()));
        let p2 = inputs.get(&(conn.to_node.clone(), conn.to_socket.clone()));

        if let (Some(&p1), Some(&p2)) = (p1, p2) {
            let color = Color32::from_rgb(0xd0, 0x8a, 0x3c);
            painter.add(bezier(p1, p2, Stroke::new(2.5, color)));
        }
    }
}

/// Draws the wire being dragged from a selected output socket to the pointer.
///
/// Draws nothing when no wire is being dragged or its output socket is off screen.
pub(super) fn draw_active(
    painter: &egui::Painter,
    app: &PailuneApp,
    outputs: &SocketMap,
    pointer_pos: Pos2,
) {
    let Some((from_node, from_sock, true)) = &app.creator.connecting_socket else {
        return;
    };
    let Some(&p1) = outputs.get(&(from_node.clone(), from_sock.clone())) else {
        return;
    };
    painter.add(bezier(p1, pointer_pos, Stroke::new(2.0, Color32::WHITE)));
}

/// Builds a cubic bezier from `p1` to `p2`.
///
/// The control points are pulled horizontally, so the wire leaves and enters its
/// sockets sideways.
fn bezier(p1: Pos2, p2: Pos2, stroke: Stroke) -> egui::epaint::CubicBezierShape {
    let dx = (p2.x - p1.x).abs();
    let offset_x = (dx * 0.5).max(40.0);
    let c1 = p1 + Vec2::new(offset_x, 0.0);
    let c2 = p2 - Vec2::new(offset_x, 0.0);
    egui::epaint::CubicBezierShape::from_points_stroke(
        [p1, c1, c2, p2],
        false,
        Color32::TRANSPARENT,
        stroke,
    )
}
