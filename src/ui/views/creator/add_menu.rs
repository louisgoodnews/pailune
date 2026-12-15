//! Add Node menu in the Visual Creator toolbar, grouping node entries under section labels.

use super::{menu_actions, menu_sources};
use crate::ui::PailuneApp;
use crate::ui::theme::muted;
use crate::visual::graph::Node;
use eframe::egui::{self, RichText};

/// Vertical canvas position, in points, that every new node is placed at.
const NEW_NODE_Y: f32 = 150.0;

/// Renders the Add Node menu, with one labelled section per node category.
pub(super) fn render(ui: &mut egui::Ui, app: &mut PailuneApp) {
    egui::ComboBox::from_id_salt("add_node_menu")
        .selected_text("+ Add Node")
        .show_ui(ui, |ui| {
            section_label(ui, "SOURCES");
            menu_sources::source_entries(ui, app);

            ui.separator();
            section_label(ui, "OPERATORS");
            menu_sources::operator_entries(ui, app);

            ui.separator();
            section_label(ui, "ACTIONS");
            menu_actions::action_entries(ui, app);

            ui.separator();
            section_label(ui, "TARGET");
            menu_actions::target_entries(ui, app);
        });
}

/// Adds a node to the graph at canvas column `x`, offset by the current pan.
pub(super) fn add_node_at(app: &mut PailuneApp, x: f32, node: Node) {
    let pan = app.creator.pan;
    app.creator
        .graph
        .add_node(node.with_pos(x - pan[0], NEW_NODE_Y - pan[1]));
}

/// Renders a small bold heading inside the Add Node menu.
fn section_label(ui: &mut egui::Ui, text: &str) {
    ui.label(RichText::new(text).small().strong().color(muted()));
}
