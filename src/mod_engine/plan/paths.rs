//! Works out where a file goes in the game folder, matching its case.

pub use super::super::placement::Placement;
use crate::config::Config;
use std::path::{Path, PathBuf};

/// Resolves the absolute game path for `rel` under the given placement.
/// Only plain relative paths qualify: nothing a mod ships may be linked
/// outside the game folder (`..`, root or drive prefixes are refused).
pub(super) fn destination(config: &Config, rel: &Path, place: Placement) -> Option<PathBuf> {
    let plain = rel
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)));
    if !plain {
        tracing::warn!(path = %rel.display(), "refusing a mod path outside the game folder");
        return None;
    }
    let game = &config.game.dir;
    let inside = match place {
        Placement::Mirror => Some(rel.to_path_buf()),
        Placement::Bin64 => rel.file_name().map(|name| Path::new("bin64").join(name)),
        // Packed and prebuilt content reaches the game through the overlay.
        Placement::Pack
        | Placement::PrebuiltGroup
        | Placement::JsonPatch
        | Placement::TextPatch
        | Placement::NeedsPaz(_)
        | Placement::Skip => None,
    };
    inside.map(|inside| resolve_case(game, &inside))
}

/// Joins `rel` onto `base`, reusing existing entries that differ only in
/// letter case. Windows games under Proton see `Bin64` and `bin64` as one
/// directory; on Linux they would be two.
pub fn resolve_case(base: &Path, rel: &Path) -> PathBuf {
    rel.components().fold(base.to_path_buf(), |dir, component| {
        let name = component.as_os_str();
        let wanted = name.to_string_lossy().to_lowercase();
        let existing = match dir.join(name).exists() {
            true => None,
            false => std::fs::read_dir(&dir).ok().and_then(|entries| {
                entries
                    .filter_map(|e| e.ok())
                    .map(|e| e.file_name())
                    .find(|n| n.to_string_lossy().to_lowercase() == wanted)
            }),
        };
        dir.join(existing.as_deref().unwrap_or(name))
    })
}
