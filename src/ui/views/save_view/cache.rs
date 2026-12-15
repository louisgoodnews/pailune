//! Cache of search results for the save tree, kept in egui's memory per save slot.

use super::hits::{Hits, hits};
use crate::savefile::view::Node;
use eframe::egui;
use std::sync::Arc;

/// Tree address and search text a cached result belongs to.
type CacheKey = (usize, String);

/// The search result for `needle`, cached in egui's memory by slot, tree
/// (a reopened slot is a new tree) and text.
pub(super) fn cached_hits(
    ui: &egui::Ui,
    slot: &str,
    tree: &[Node],
    needle: &str,
) -> Arc<Vec<Hits>> {
    let id = egui::Id::unique(("pailune_save_hits", slot));
    let key = (tree.as_ptr() as usize, needle.to_string());
    let cached: Option<(CacheKey, Arc<Vec<Hits>>)> = ui.data(|d| d.get_temp(id));
    match cached {
        Some((query, hits)) if query == key => hits,
        _ => {
            let fresh = Arc::new(tree.iter().map(|n| hits(n, needle)).collect::<Vec<_>>());
            ui.data_mut(|d| d.insert_temp(id, (key, fresh.clone())));
            fresh
        }
    }
}
