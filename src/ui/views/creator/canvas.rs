//! Canvas for the Visual Creator: draws one frame of the node graph and applies the edits made on it.

use super::frame::FrameState;
use super::{grid, navigation, nodes, wires};
use crate::ui::intent::CreatorAction;
use crate::ui::theme;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, CornerRadius, Pos2, Vec2};

/// Renders the pannable, zoomable node graph canvas.
///
/// Edits made during the frame (new wires, cleared wires, deleted nodes) are
/// applied after the node pass. Delete requests are queued as actions.
pub(super) fn render_canvas(ui: &mut egui::Ui, app: &mut PailuneApp, actions: &mut Vec<Action>) {
    let (rect, response) =
        ui.allocate_exact_size(ui.available_size(), egui::Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    // Canvas background
    painter.rect_filled(
        rect,
        CornerRadius::ZERO,
        theme::card_frame(ui.visuals()).fill,
    );

    navigation::apply(ui, &response, app);

    let origin = rect.min + Vec2::new(app.creator.pan[0], app.creator.pan[1]);
    grid::draw(&painter, rect, origin);

    let pointer_pos = ui.input(|i| i.pointer.hover_pos()).unwrap_or(Pos2::ZERO);

    // Cancel wire dragging on right click
    if ui.input(|i| i.pointer.button_clicked(egui::PointerButton::Secondary)) {
        app.creator.connecting_socket = None;
    }

    let mut frame = FrameState::default();
    nodes::draw_all(ui, &painter, app, origin, pointer_pos, &mut frame);

    for (from_node, from_sock, to_node, to_sock) in frame.connections_to_add {
        let _ = app
            .creator
            .graph
            .connect(&from_node, &from_sock, &to_node, &to_sock);
    }
    if frame.clear_connecting {
        app.creator.connecting_socket = None;
    }
    if let Some(conn) = frame.new_connecting {
        app.creator.connecting_socket = Some(conn);
    }

    if response.drag_stopped() {
        app.creator.dragging_node = None;
    }

    // Delete requested nodes
    for id in frame.nodes_to_delete {
        actions.push(Action::Creator(CreatorAction::DeleteNode(id)));
    }

    wires::draw_connections(&painter, app, &frame.output_sockets, &frame.input_sockets);
    wires::draw_active(&painter, app, &frame.output_sockets, pointer_pos);
}
