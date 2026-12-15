//! ASI plugins in the game folder (decision D-12): which are there, which
//! mod each belongs to, and their settings files.

use crate::symlink::LinkRecord;
use std::path::{Path, PathBuf};

/// Folders the Ultimate ASI Loader loads plugins from, relative to `bin64/`.
const FOLDERS: [&str; 3] = ["", "scripts", "plugins"];

/// One `.asi` plugin in the game folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugin {
    /// Path relative to `bin64/`.
    pub name: String,
    pub path: PathBuf,
    /// The Pailune mod that deployed it; `None` when installed otherwise.
    pub owner: Option<String>,
    /// Its settings file (`<stem>.ini` next to it), if any.
    pub ini: Option<PathBuf>,
}

/// The mod a deployed file comes from: the first folder below staging.
fn owner(path: &Path, links: &[LinkRecord], staging: &Path) -> Option<String> {
    links
        .iter()
        .find(|l| l.target == path)
        .and_then(|l| l.source.strip_prefix(staging).ok())
        .and_then(|rel| rel.components().next())
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
}

/// Every plugin below `bin64`, sorted by name.
pub fn scan(bin64: &Path, links: &[LinkRecord], staging: &Path) -> Vec<Plugin> {
    let mut found: Vec<Plugin> = FOLDERS
        .iter()
        .flat_map(|folder| std::fs::read_dir(bin64.join(folder)).into_iter().flatten())
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x.eq_ignore_ascii_case("asi")))
        .map(|path| {
            let ini = path.with_extension("ini");
            Plugin {
                name: path
                    .strip_prefix(bin64)
                    .unwrap_or(&path)
                    .to_string_lossy()
                    .into_owned(),
                owner: owner(&path, links, staging),
                ini: ini.is_file().then_some(ini),
                path,
            }
        })
        .collect();
    found.sort_by_key(|p| p.name.to_lowercase());
    found
}

#[cfg(test)]
pub(crate) mod tests;
