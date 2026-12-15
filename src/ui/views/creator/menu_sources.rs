//! Add Node menu entries for data sources and operators.

use super::add_menu::add_node_at;
use super::ids::rand_id;
use crate::ui::PailuneApp;
use crate::visual::graph::{ItemMatchMode, MathOp, Node, NodeType};
use eframe::egui;

/// Renders the source entries, each adding its node to the source column.
pub(super) fn source_entries(ui: &mut egui::Ui, app: &mut PailuneApp) {
    if ui.button("Item Query Node").clicked() {
        let id = format!("item_{:x}", rand_id());
        let node = Node::new(
            id,
            "Item Query",
            NodeType::ItemSource {
                item_name: "Arrow".into(),
                match_mode: ItemMatchMode::Contains,
            },
        );
        add_node_at(app, 150.0, node);
    }
    if ui.button("Drop Set Query Node").clicked() {
        let id = format!("drop_{:x}", rand_id());
        let node = Node::new(
            id,
            "Drop Set Query",
            NodeType::DropSetSource {
                table_name: "DropSet_Middle_Animal_Common".into(),
                item_filter: None,
            },
        );
        add_node_at(app, 150.0, node);
    }
    if ui.button("Number Constant").clicked() {
        let id = format!("num_{:x}", rand_id());
        let node = Node::new(
            id,
            "Number Value",
            NodeType::NumberConstant { value: 100.0 },
        );
        add_node_at(app, 150.0, node);
    }
}

/// Renders the operator entries, each adding its node to the operator column.
pub(super) fn operator_entries(ui: &mut egui::Ui, app: &mut PailuneApp) {
    if ui.button("Math Operation Node").clicked() {
        let id = format!("math_{:x}", rand_id());
        let node = Node::new(
            id,
            "Math Multiplier",
            NodeType::MathOperation {
                op: MathOp::Multiply,
                operand: 5.0,
            },
        );
        add_node_at(app, 250.0, node);
    }
}
