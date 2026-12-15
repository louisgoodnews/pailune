//! Add Node menu entries for actions and the mod target.

use super::add_menu::add_node_at;
use super::ids::rand_id;
use crate::ui::PailuneApp;
use crate::visual::graph::{Node, NodeType};
use eframe::egui;

/// Renders the action entries, each adding its node to the action column.
pub(super) fn action_entries(ui: &mut egui::Ui, app: &mut PailuneApp) {
    if ui.button("Set Stack Limit").clicked() {
        let id = format!("act_stack_{:x}", rand_id());
        let node = Node::new(
            id,
            "Set Stack Limit",
            NodeType::SetItemStackLimit { max_stack: 999 },
        );
        add_node_at(app, 450.0, node);
    }
    if ui.button("Set Drop Rate").clicked() {
        let id = format!("act_rate_{:x}", rand_id());
        let node = Node::new(
            id,
            "Set Drop Rate",
            NodeType::SetDropRate {
                rate_percent: 100.0,
            },
        );
        add_node_at(app, 450.0, node);
    }
    if ui.button("Set Loot Quantity").clicked() {
        let id = format!("act_qty_{:x}", rand_id());
        let node = Node::new(
            id,
            "Set Loot Quantity",
            NodeType::SetDropQuantity {
                min_amount: 10,
                max_amount: 30,
            },
        );
        add_node_at(app, 450.0, node);
    }
    if ui.button("Set Bounty Price").clicked() {
        let id = format!("act_price_{:x}", rand_id());
        let node = Node::new(
            id,
            "Set Bounty Price",
            NodeType::SetBountyPrice { price: 50000 },
        );
        add_node_at(app, 450.0, node);
    }
}

/// Renders the target entry, which adds the mod configuration node.
pub(super) fn target_entries(ui: &mut egui::Ui, app: &mut PailuneApp) {
    if ui.button("Mod Target Config").clicked() {
        let id = format!("target_{:x}", rand_id());
        let node = Node::new(
            id,
            "Mod Configuration",
            NodeType::ModTarget {
                title: app.creator.graph.title.clone(),
                author: "Pailune Creator".into(),
                version: "1.0.0".into(),
                description: "Custom visual mod".into(),
            },
        );
        add_node_at(app, 700.0, node);
    }
}
