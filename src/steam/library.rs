//! Finding the game through Steam's own library configuration.

use super::vdf::{self, Vdf};
use std::fs;
use std::path::{Path, PathBuf};

/// Existing Steam installations of this platform, without duplicates.
pub fn steam_roots() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(crate::platform::home);
    let mut roots: Vec<PathBuf> = crate::platform::steam_roots(&home)
        .into_iter()
        .filter_map(|p| fs::canonicalize(p).ok())
        .collect();
    roots.dedup();
    roots
}

/// Library folders listed in `<root>/steamapps/libraryfolders.vdf`.
fn libraries(root: &Path) -> Vec<PathBuf> {
    let file = root.join("steamapps/libraryfolders.vdf");
    let listed: Vec<PathBuf> = fs::read_to_string(file)
        .map(|text| vdf::parse(&text))
        .ok()
        .and_then(|doc| doc.get("libraryfolders").cloned())
        .map(|folders| {
            folders
                .entries()
                .iter()
                .filter_map(|(_, f)| f.get("path").and_then(Vdf::as_str).map(PathBuf::from))
                .collect()
        })
        .unwrap_or_default();
    std::iter::once(root.to_path_buf()).chain(listed).collect()
}

/// The install directory named by `appmanifest_<id>.acf` in a library.
fn installed_in(library: &Path, app_id: u32) -> Option<PathBuf> {
    let manifest = library.join(format!("steamapps/appmanifest_{app_id}.acf"));
    let doc = vdf::parse(&fs::read_to_string(manifest).ok()?);
    let dir = doc.get("AppState")?.get("installdir")?.as_str()?;
    Some(library.join("steamapps/common").join(dir)).filter(|p| p.is_dir())
}

/// Searches every Steam library for the game; returns its install directory.
pub fn find_game(app_id: u32) -> Option<PathBuf> {
    find_app(app_id)
}

/// Install directory of any Steam app or tool (e.g. a Steam Linux Runtime).
pub fn find_app(app_id: u32) -> Option<PathBuf> {
    steam_roots()
        .iter()
        .flat_map(|root| libraries(root))
        .find_map(|library| installed_in(&library, app_id))
}

#[cfg(test)]
pub(crate) mod tests;
