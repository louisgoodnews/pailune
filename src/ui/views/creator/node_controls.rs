//! Parameter widgets shown inside a node card on the Visual Creator canvas.

use crate::visual::graph::{ItemMatchMode, MathOp, Node, NodeType};
use eframe::egui::{self, RichText};

/// Renders specific parameter widgets inside a node frame.
pub(super) fn render_node_controls(ui: &mut egui::Ui, node: &mut Node) {
    match &mut node.node_type {
        NodeType::ItemSource {
            item_name,
            match_mode,
        } => {
            ui.label(RichText::new("Item Name:").small());
            ui.text_edit_singleline(item_name);
            egui::ComboBox::from_id_salt(format!("match_{}", node.id))
                .selected_text(match match_mode {
                    ItemMatchMode::Exact => "Exact Match",
                    ItemMatchMode::Contains => "Contains",
                    ItemMatchMode::All => "All Items",
                })
                .show_ui(ui, |ui| {
                    ui.selectable_value(match_mode, ItemMatchMode::Exact, "Exact Match");
                    ui.selectable_value(match_mode, ItemMatchMode::Contains, "Contains");
                    ui.selectable_value(match_mode, ItemMatchMode::All, "All Items");
                });
        }
        NodeType::DropSetSource { table_name, .. } => {
            ui.label(RichText::new("Drop Set Table:").small());
            ui.text_edit_singleline(table_name);
        }
        NodeType::WantedPriceSource { record_name } => {
            ui.label(RichText::new("Wanted Entry:").small());
            ui.text_edit_singleline(record_name);
        }
        NodeType::NumberConstant { value } => {
            ui.label(RichText::new("Value:").small());
            ui.add(egui::DragValue::new(value).speed(1.0));
        }
        NodeType::MathOperation { op, operand } => {
            egui::ComboBox::from_id_salt(format!("op_{}", node.id))
                .selected_text(format!("{op:?}"))
                .show_ui(ui, |ui| {
                    ui.selectable_value(op, MathOp::Multiply, "Multiply (x)");
                    ui.selectable_value(op, MathOp::Add, "Add (+)");
                    ui.selectable_value(op, MathOp::Subtract, "Subtract (-)");
                    ui.selectable_value(op, MathOp::ClampMin, "Clamp Minimum");
                    ui.selectable_value(op, MathOp::ClampMax, "Clamp Maximum");
                });
            ui.add(egui::DragValue::new(operand).speed(0.5));
        }
        NodeType::SetItemStackLimit { max_stack } => {
            ui.label(RichText::new("Max Stack Limit:").small());
            ui.add(egui::Slider::new(max_stack, 1..=99999).logarithmic(true));
        }
        NodeType::SetDropRate { rate_percent } => {
            ui.label(RichText::new("Drop Chance:").small());
            ui.add(egui::Slider::new(rate_percent, 0.0..=100.0).suffix("%"));
        }
        NodeType::SetDropQuantity {
            min_amount,
            max_amount,
        } => {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Min:").small());
                ui.add(egui::DragValue::new(min_amount).speed(1.0));
                ui.label(RichText::new("Max:").small());
                ui.add(egui::DragValue::new(max_amount).speed(1.0));
            });
        }
        NodeType::SetBountyPrice { price } => {
            ui.label(RichText::new("Reward Coins:").small());
            ui.add(egui::DragValue::new(price).speed(100.0));
        }
        NodeType::ModTarget {
            title,
            version,
            author,
            description,
        } => {
            ui.label(RichText::new("Mod Title:").small());
            ui.text_edit_singleline(title);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Ver:").small());
                ui.text_edit_singleline(version);
                ui.label(RichText::new("By:").small());
                ui.text_edit_singleline(author);
            });
            ui.label(RichText::new("Description:").small());
            ui.text_edit_singleline(description);
        }
    }
}
