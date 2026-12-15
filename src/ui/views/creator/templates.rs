//! Template picker in the Visual Creator toolbar, which loads a preset graph.

use crate::ui::Action;
use crate::ui::intent::CreatorAction;
use eframe::egui;

/// Renders the template picker and queues a load action for the chosen template.
pub(super) fn render(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    egui::ComboBox::from_id_salt("template_select")
        .selected_text("Templates")
        .show_ui(ui, |ui| {
            if ui
                .selectable_label(false, "★ Mega Stacks (Arrows & Potions)")
                .clicked()
            {
                actions.push(load_template("mega_stacks"));
            }
            if ui
                .selectable_label(false, "★ Hunting & Animal Yields (100% Drops)")
                .clicked()
            {
                actions.push(load_template("loot_bounty"));
            }
            if ui
                .selectable_label(false, "★ Crate Coin Rewards (100 Coins)")
                .clicked()
            {
                actions.push(load_template("crate_coins"));
            }
        });
}

/// Builds the action that loads the template with the given key.
fn load_template(key: &str) -> Action {
    Action::Creator(CreatorAction::LoadTemplate(key.into()))
}
