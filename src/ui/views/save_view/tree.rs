//! The save tree: nested collapsible nodes with search filtering, list-item buttons and the per-level child limit.

use super::hits::Hits;
use super::value_field::value_field;
use crate::savefile::view::{ListItem, Node};
use crate::ui::theme::muted;
use crate::ui::{Action, BackupAction};
use eframe::egui::{self, RichText};
use std::collections::BTreeMap;

/// What every level of the tree needs: search state and the typed values.
pub(super) struct Walk<'a> {
    /// True while a search is active, which opens every matching section.
    pub(super) searching: bool,
    /// Typed values, keyed by their offset in the save body.
    pub(super) edits: &'a mut BTreeMap<usize, String>,
    /// Actions raised while drawing the tree, collected for the caller.
    pub(super) actions: &'a mut Vec<Action>,
}

/// Children shown per level before "… more".
pub(super) const SHOWN: usize = 300;

/// Renders one tree node: a list item row, a value field, a leaf label, or a collapsible section.
pub(super) fn node(ui: &mut egui::Ui, n: &Node, hit: &Hits, path: &str, walk: &mut Walk) {
    if let Some(item) = &n.list_item {
        list_item_row(ui, n, item, hit, path, walk);
        return;
    }
    match (&n.edit, n.children.is_empty()) {
        (Some(value), _) => value_field(ui, value, walk.edits),
        (None, true) => drop(ui.label(&n.label)),
        (None, false) => section(ui, n, hit, path, walk),
    }
}

/// Renders a list item with its duplicate and delete buttons, followed by its section.
fn list_item_row(
    ui: &mut egui::Ui,
    n: &Node,
    item: &ListItem,
    hit: &Hits,
    path: &str,
    walk: &mut Walk,
) {
    ui.horizontal(|ui| {
        if ui
            .small_button("📋 Duplicate")
            .on_hover_text("Duplicate this item")
            .clicked()
        {
            walk.actions
                .push(Action::Backup(BackupAction::DuplicateListItem {
                    list_at: item.list_at,
                    index: item.index,
                    label: format!("duplicate item #{} in list", item.index),
                }));
        }
        if ui
            .small_button("🗑 Delete")
            .on_hover_text("Delete this item from the list")
            .clicked()
        {
            walk.actions
                .push(Action::Backup(BackupAction::DeleteListItem {
                    list_at: item.list_at,
                    index: item.index,
                    label: format!("delete item #{} from list", item.index),
                }));
        }
        section(ui, n, hit, path, walk);
    });
}

/// Renders a collapsible section whose children are the node's children.
fn section(ui: &mut egui::Ui, n: &Node, hit: &Hits, path: &str, walk: &mut Walk) {
    egui::CollapsingHeader::new(&n.label)
        .id_salt(path)
        .open(walk.searching.then_some(true))
        .show(ui, |ui| level(ui, &n.children, &hit.children, path, walk));
}

/// Renders one level of the tree: the nodes that match the search, up to `SHOWN` of them.
pub(super) fn level(ui: &mut egui::Ui, nodes: &[Node], hits: &[Hits], path: &str, walk: &mut Walk) {
    let visible: Vec<(usize, &Node, &Hits)> = nodes
        .iter()
        .zip(hits)
        .enumerate()
        .filter(|(_, (_, h))| h.shown)
        .map(|(i, (n, h))| (i, n, h))
        .collect();
    visible
        .iter()
        .take(SHOWN)
        .for_each(|(i, n, h)| node(ui, n, h, &format!("{path}/{i}"), walk));
    if visible.len() > SHOWN {
        ui.label(
            RichText::new(format!(
                "… {} more (narrow the search)",
                visible.len() - SHOWN
            ))
            .color(muted()),
        );
    }
}
