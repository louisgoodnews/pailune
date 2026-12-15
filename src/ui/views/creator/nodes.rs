//! Node pass of the Visual Creator canvas: draws each node card with its controls and sockets.

use super::frame::FrameState;
use super::{card, node_controls, sockets};
use crate::ui::PailuneApp;
use crate::visual::graph::Node;
use eframe::egui::{self, Pos2, Rect, Vec2};

/// Width of every node card on the canvas, in points.
const NODE_WIDTH: f32 = 240.0;

/// Draws every node in the graph.
///
/// Socket positions and pending edits are recorded in `frame`, to be applied by
/// the caller once the pass is done.
pub(super) fn draw_all(
    ui: &mut egui::Ui,
    painter: &egui::Painter,
    app: &mut PailuneApp,
    origin: Pos2,
    pointer_pos: Pos2,
    frame: &mut FrameState,
) {
    for node in &mut app.creator.graph.nodes {
        let node_rect = card_rect(origin, node);
        let is_selected = app.creator.selected_node.as_deref() == Some(&node.id);
        card::draw_background(painter, node_rect, is_selected);

        let header_rect = Rect::from_min_size(node_rect.min, egui::vec2(NODE_WIDTH, 28.0));
        card::draw_header(painter, header_rect, node);
        if card::delete_clicked(ui, header_rect) {
            frame.nodes_to_delete.push(node.id.clone());
        }
        if card::drag_header(ui, header_rect, node) {
            app.creator.selected_node = Some(node.id.clone());
            app.creator.dragging_node = Some(node.id.clone());
        }

        // Node inner UI controls
        let content_rect = Rect::from_min_max(
            node_rect.min + Vec2::new(14.0, 32.0),
            node_rect.max - Vec2::new(14.0, 8.0),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(content_rect), |ui| {
            node_controls::render_node_controls(ui, node);
        });

        sockets::draw_inputs(
            ui,
            painter,
            node,
            node_rect,
            pointer_pos,
            app.creator.connecting_socket.as_ref(),
            frame,
        );
        sockets::draw_outputs(ui, painter, node, node_rect, pointer_pos, frame);
    }
}

/// Returns the screen rectangle of a node card, sized to fit its sockets.
///
/// Uses the node's position before any drag applied in this frame.
fn card_rect(origin: Pos2, node: &Node) -> Rect {
    let node_min = origin + Vec2::new(node.pos[0], node.pos[1]);
    let estimated_height =
        80.0 + (node.inputs.len().max(node.outputs.len()) as f32) * 26.0 + 30.0;
    Rect::from_min_size(node_min, egui::vec2(NODE_WIDTH, estimated_height))
}
