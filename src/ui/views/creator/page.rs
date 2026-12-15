//! Page layout for the Visual Creator: toolbar, status line, canvas and diff preview.

use super::{canvas, diff_preview, toolbar};
use crate::ui::theme;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the complete Visual Creator page.
///
/// Returns the actions the user triggered on this frame, in the order they were
/// raised.
pub fn show(ui: &mut egui::Ui, app: &mut PailuneApp) -> Vec<Action> {
    let mut actions = Vec::new();

    toolbar::render(ui, app, &mut actions);
    status_line(ui, app);
    ui.separator();

    // Main area: the canvas takes the space left over by the diff preview.
    let preview_height = if app.creator.show_diff_preview {
        160.0
    } else {
        0.0
    };
    let canvas_height = (ui.available_height() - preview_height - 10.0).max(200.0);

    ui.allocate_ui(egui::vec2(ui.available_width(), canvas_height), |ui| {
        canvas::render_canvas(ui, app, &mut actions);
    });

    if app.creator.show_diff_preview {
        ui.separator();
        diff_preview::render_diff_preview(ui, app);
    }

    actions
}

/// Shows the last status message left by a toolbar action, if there is one.
fn status_line(ui: &mut egui::Ui, app: &PailuneApp) {
    let Some((msg, level)) = &app.creator.status_feedback else {
        return;
    };
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(RichText::new(msg).color(theme::level_color(*level)));
    });
}
