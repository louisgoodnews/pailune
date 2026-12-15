//! Socket drawing and hit testing for Visual Creator nodes.

use super::frame::FrameState;
use super::socket_color::socket_color;
use crate::visual::graph::{Node, SocketType};
use eframe::egui::{self, Color32, Pos2, Rect, Stroke, Vec2};

/// Draws the input sockets on the left edge of a node and records where each one is.
///
/// A click on an input socket completes the wire being dragged, if there is one.
pub(super) fn draw_inputs(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    node: &Node,
    node_rect: Rect,
    pointer_pos: Pos2,
    connecting: Option<&(String, String, bool)>,
    frame: &mut FrameState,
) {
    for (i, sock) in node.inputs.iter().enumerate() {
        let sock_pos = node_rect.left_top() + Vec2::new(0.0, 42.0 + (i as f32) * 24.0);
        frame
            .input_sockets
            .insert((node.id.clone(), sock.id.clone()), sock_pos);

        paint_socket(painter, sock_pos, sock.socket_type);
        let clicked = ui.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary));
        if hovered(painter, sock_pos, pointer_pos) && clicked {
            complete_wire(&node.id, &sock.id, connecting, frame);
        }
    }
}

/// Draws the output sockets on the right edge of a node and records where each one is.
///
/// A click on an output socket starts a new wire from it.
pub(super) fn draw_outputs(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    node: &Node,
    node_rect: Rect,
    pointer_pos: Pos2,
    frame: &mut FrameState,
) {
    for (i, sock) in node.outputs.iter().enumerate() {
        let sock_pos = node_rect.right_top() + Vec2::new(0.0, 42.0 + (i as f32) * 24.0);
        frame
            .output_sockets
            .insert((node.id.clone(), sock.id.clone()), sock_pos);

        paint_socket(painter, sock_pos, sock.socket_type);
        let clicked = ui.input(|i| i.pointer.button_clicked(egui::PointerButton::Primary));
        if hovered(painter, sock_pos, pointer_pos) && clicked {
            frame.new_connecting = Some((node.id.clone(), sock.id.clone(), true));
        }
    }
}

/// Paints one socket dot in its type colour, with a black outline.
fn paint_socket(painter: &egui::Painter, pos: Pos2, socket_type: SocketType) {
    painter.circle_filled(pos, 5.0, socket_color(socket_type));
    painter.circle_stroke(pos, 5.0, Stroke::new(1.0, Color32::BLACK));
}

/// Returns true when the pointer is over the socket, and paints a highlight ring if so.
fn hovered(painter: &egui::Painter, pos: Pos2, pointer_pos: Pos2) -> bool {
    let sock_hit = Rect::from_center_size(pos, egui::vec2(14.0, 14.0));
    if !sock_hit.contains(pointer_pos) {
        return false;
    }
    painter.circle_stroke(pos, 8.0, Stroke::new(1.5, Color32::WHITE));
    true
}

/// Completes a wire at an input socket, if a wire is being dragged from an output.
///
/// Any active wire is cleared either way, as in the original interaction.
fn complete_wire(
    node_id: &str,
    socket_id: &str,
    connecting: Option<&(String, String, bool)>,
    frame: &mut FrameState,
) {
    let Some((from_node, from_sock, is_output)) = connecting else {
        return;
    };
    if *is_output && from_node.as_str() != node_id {
        frame.connections_to_add.push((
            from_node.clone(),
            from_sock.clone(),
            node_id.to_string(),
            socket_id.to_string(),
        ));
    }
    frame.clear_connecting = true;
}
