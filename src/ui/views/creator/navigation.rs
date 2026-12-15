//! Pan and zoom input for the Visual Creator canvas.

use crate::ui::PailuneApp;
use eframe::egui;

/// Applies this frame's zoom and pan input to the canvas view.
///
/// Scrolling over the canvas zooms, clamped to 0.5..=2.0. A primary-button drag
/// pans only when no node is being dragged, and a middle-button drag always pans.
pub(super) fn apply(ui: &egui::Ui, response: &egui::Response, app: &mut PailuneApp) {
    let scroll_delta = ui.input(|i| i.smooth_scroll_delta.y);
    if response.hovered() && scroll_delta.abs() > 0.0 {
        let factor = if scroll_delta > 0.0 { 1.1 } else { 0.9 };
        app.creator.zoom = (app.creator.zoom * factor).clamp(0.5, 2.0);
    }
    if response.dragged_by(egui::PointerButton::Primary) && app.creator.dragging_node.is_none() {
        pan_by(app, response.drag_delta());
    }
    if response.dragged_by(egui::PointerButton::Middle) {
        pan_by(app, response.drag_delta());
    }
}

/// Moves the canvas view by `delta` points.
fn pan_by(app: &mut PailuneApp, delta: egui::Vec2) {
    app.creator.pan[0] += delta.x;
    app.creator.pan[1] += delta.y;
}
