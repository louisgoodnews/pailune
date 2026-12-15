//! Parts of one node card on the Visual Creator canvas: background, header, delete button and drag handle.

use crate::ui::theme::accent;
use crate::visual::graph::{Node, NodeCategory};
use eframe::egui::{self, Color32, CornerRadius, Rect, Stroke, Vec2};

/// Paints the card background, with an accent border when the node is selected.
pub(super) fn draw_background(painter: &egui::Painter, rect: Rect, selected: bool) {
    let border_stroke = if selected {
        Stroke::new(2.0, accent())
    } else {
        Stroke::new(1.0, Color32::from_white_alpha(30))
    };
    painter.rect(
        rect,
        CornerRadius::same(6),
        Color32::from_rgb(0x1e, 0x22, 0x2a),
        border_stroke,
        egui::StrokeKind::Inside,
    );
}

/// Paints the header bar, coloured by the node's category, with the node title.
pub(super) fn draw_header(painter: &egui::Painter, header_rect: Rect, node: &Node) {
    let header_bg = match node.category {
        NodeCategory::Source => Color32::from_rgb(0x28, 0x34, 0x44),
        NodeCategory::Operator => Color32::from_rgb(0x28, 0x40, 0x30),
        NodeCategory::Action => Color32::from_rgb(0x44, 0x34, 0x28),
        NodeCategory::Target => Color32::from_rgb(0x3e, 0x28, 0x44),
    };
    painter.rect_filled(header_rect, CornerRadius::same(6), header_bg);
    painter.text(
        header_rect.min + Vec2::new(8.0, 14.0),
        egui::Align2::LEFT_CENTER,
        &node.title,
        egui::FontId::proportional(13.0),
        Color32::WHITE,
    );
}

/// Draws the small delete button in the header's corner and reports whether it was clicked.
pub(super) fn delete_clicked(ui: &mut egui::Ui, header_rect: Rect) -> bool {
    let del_rect = Rect::from_min_size(
        header_rect.max - Vec2::new(22.0, 22.0),
        egui::vec2(18.0, 18.0),
    );
    ui.put(del_rect, egui::Button::new("🗙").small()).clicked()
}

/// Makes the header draggable and moves the node by this frame's drag.
///
/// Returns true when the header was dragged this frame.
pub(super) fn drag_header(ui: &mut egui::Ui, header_rect: Rect, node: &mut Node) -> bool {
    let header_resp = ui.allocate_rect(header_rect, egui::Sense::drag());
    if !header_resp.dragged() {
        return false;
    }
    node.pos[0] += header_resp.drag_delta().x;
    node.pos[1] += header_resp.drag_delta().y;
    true
}
