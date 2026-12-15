//! Collects the files a mod deploys, as mod files.

pub use super::super::placement::{Placement, placement};
use super::ModFile;
use super::installer;
use crate::error::Result;
use std::path::Path;
use walkdir::WalkDir;

/// Every deployable file of a mod. FOMOD mods deploy what their installer
/// resolves to for the stored choices; for multi-variant mods only the
/// chosen variant (default: the first) and the shared root files are included.
/// A mod with a broken installer deploys nothing: its folders hold every
/// option at once, so deploying them as they are would mix alternatives. It
/// is logged and shown in the details panel instead of blocking every Apply.
pub fn deployable_files(mod_root: &Path, variant: Option<&str>) -> Result<Vec<ModFile>> {
    let installer = match installer(mod_root) {
        Ok(installer) => installer,
        Err(err) => {
            tracing::warn!(mod_root = %mod_root.display(), %err, "not deploying a mod with a broken FOMOD installer");
            return Ok(Vec::new());
        }
    };
    if let Some(installer) = installer {
        let selection = crate::fomod::Selection::decode(variant);
        return Ok(
            crate::fomod::resolve(mod_root, &installer, selection.as_ref())
                .into_iter()
                .map(|(source, rel)| ModFile {
                    place: placement(&rel),
                    source,
                    rel,
                })
                .filter(|f| f.place != Placement::Skip)
                .collect(),
        );
    }
    // Layout folders: one is a wrapper (always "chosen"), several are
    // options; without any, alternative JSON files may be the options.
    let options = match super::super::variants::layout_folders(mod_root) {
        folders if folders.is_empty() => super::super::variants::variants(mod_root),
        folders => folders,
    };
    let chosen = super::super::variants::effective(&options, variant).cloned();
    WalkDir::new(mod_root)
        .sort_by_file_name()
        .into_iter()
        .filter(|entry| entry.as_ref().map_or(true, |e| e.file_type().is_file()))
        .map(|entry| {
            let source = entry?.into_path();
            let full = source
                .strip_prefix(mod_root)
                .unwrap_or(&source)
                .to_path_buf();
            // Option folders only hold files (a root file is never one).
            let first = full
                .components()
                .next()
                .filter(|_| full.components().count() > 1)
                .map(|c| c.as_os_str().to_string_lossy().into_owned());
            // Alternative JSON files are options by their relative path.
            let key = full.to_string_lossy().replace('\\', "/");
            let rel = match first.filter(|f| options.contains(f)) {
                Some(f) if Some(&f) == chosen.as_ref() => {
                    Some(full.strip_prefix(&f).unwrap_or(&full).to_path_buf())
                }
                Some(_) => None,
                None if options.contains(&key) && chosen.as_ref() != Some(&key) => None,
                None => Some(full),
            };
            Ok(rel.map(|rel| ModFile {
                place: placement(&rel),
                source,
                rel,
            }))
        })
        .filter_map(|item: Result<Option<ModFile>>| item.transpose())
        .filter(|item| {
            !matches!(
                item,
                Ok(ModFile {
                    place: Placement::Skip,
                    ..
                })
            )
        })
        .collect()
}
