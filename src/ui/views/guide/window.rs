//! Guide window frame: placement, page tabs, the reopen-at-start checkbox and the close handling.

use super::getting_started::getting_started;
use super::topic_list::topic_list;
use crate::ui::guide::steps::Facts;
use crate::ui::guide::{GuideAction, GuidePage};
use crate::ui::theme::muted;
use crate::ui::{Action, PailuneApp};
use eframe::egui::{self, RichText};

/// Renders the guide window (if open) and returns triggered actions.
pub fn show(ctx: &egui::Context, app: &mut PailuneApp) -> Vec<Action> {
    if !app.guide.open {
        return Vec::new();
    }
    let facts = app.guide_facts();
    let mut show_at_start = app.config.behavior.show_guide;
    let mut open = true;
    let inner = egui::Window::new("❓ Pailune guide")
        .open(&mut open)
        .default_width(420.0)
        // Beside the mod list, below the header, so the steps' targets stay visible.
        .pivot(egui::Align2::RIGHT_TOP)
        .default_pos(ctx.content_rect().right_top() + egui::vec2(-16.0, 96.0))
        .collapsible(false)
        .show(ctx, |ui| window_body(ui, app, &facts, &mut show_at_start))
        .and_then(|r| r.inner);
    let (mut actions, toggled) = inner.unwrap_or_default();
    actions.extend(super::super::clicked([
        (
            toggled,
            Action::Guide(GuideAction::ShowAtStart(show_at_start)),
        ),
        (!open, Action::Guide(GuideAction::Close)),
    ]));
    actions
}

/// Renders the window contents: the page tabs, the active page, and the reopen checkbox.
///
/// Returns the page's actions and whether the reopen checkbox changed this frame.
fn window_body(
    ui: &mut egui::Ui,
    app: &mut PailuneApp,
    facts: &Facts,
    show_at_start: &mut bool,
) -> (Vec<Action>, bool) {
    ui.horizontal(|ui| {
        ui.selectable_value(
            &mut app.guide.page,
            GuidePage::GettingStarted,
            "Getting started",
        );
        ui.selectable_value(&mut app.guide.page, GuidePage::Topics, "How do I…");
    });
    ui.separator();
    let actions = match app.guide.page {
        GuidePage::GettingStarted => getting_started(ui, facts),
        GuidePage::Topics => {
            topic_list(ui, &mut app.guide.query);
            Vec::new()
        }
    };
    ui.separator();
    let toggled = ui
        .checkbox(show_at_start, "Show this guide when Pailune starts")
        .changed();
    ui.label(
        RichText::new("Reopen it any time with ❓ Guide or F1.")
            .small()
            .color(muted()),
    );
    (actions, toggled)
}
