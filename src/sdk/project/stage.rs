//! Copies an exported bundle into the Pailune staging folder.

use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::Path;

/// Copies the staged bundle into the Pailune staging folder for the mod.
pub(super) fn stage_bundle(bundle_dir: &Path, mod_name: &str, staging_dir: &Path) -> Result<()> {
    let target_staged = staging_dir.join(mod_name);
    fs::create_dir_all(&target_staged).at(&target_staged)?;
    for entry in walkdir::WalkDir::new(bundle_dir)
        .min_depth(1)
        .into_iter()
        .flatten()
    {
        let p = entry.path();
        if !p.is_file() {
            continue;
        }
        let rel = p.strip_prefix(bundle_dir).unwrap();
        let dest = target_staged.join(rel);
        if let Some(parent) = dest.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::copy(p, &dest);
    }
    Ok(())
}
