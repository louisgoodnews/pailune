//! Turning an installer and the user's choices into files: flags, visible
//! steps, defaults, group rules, priorities and folder expansion.

mod conditions;
mod expand;
mod select;
mod walk;

pub use conditions::Flags;
pub use conditions::holds;
use expand::expand;
pub use select::default_selection;
use select::defaults;
pub use select::kind_of;
pub use select::selection_of;
pub use walk::Walk;
pub use walk::walk;

use super::{Config, FileInstall, Selection};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Every file to deploy, `(staged source, path in the game layout)`; when
/// two installs write the same path, the higher priority (then the later
/// one) wins.
pub fn resolve(
    mod_root: &Path,
    config: &Config,
    selection: Option<&Selection>,
) -> Vec<(PathBuf, PathBuf)> {
    let Walk {
        picks: chosen,
        flags,
        ..
    } = walk(config, selection);
    let plugin_files = chosen
        .iter()
        .flat_map(|(s, g, p)| config.steps[*s].groups[*g].plugins[*p].files.iter());
    let conditional = config
        .conditional
        .iter()
        .filter(|c| holds(&c.condition, &flags))
        .flat_map(|c| c.files.iter());
    let mut installs: Vec<&FileInstall> = config
        .required
        .iter()
        .chain(plugin_files)
        .chain(conditional)
        .collect();
    installs.sort_by_key(|i| i.priority);
    let mut by_dest: BTreeMap<String, (PathBuf, PathBuf)> = BTreeMap::new();
    installs
        .iter()
        .flat_map(|i| expand(mod_root, i))
        .for_each(|(src, dest)| {
            by_dest.insert(dest.to_string_lossy().to_lowercase(), (src, dest));
        });
    by_dest.into_values().collect()
}
