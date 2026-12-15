//! Packaging a mod: its metadata defaults, and the distribution archive.

use crate::error::Result;
use crate::mod_engine::package::PackageMetadata;
use crate::ui::{Level, PailuneApp, StatusLine};
use std::path::Path;

impl PailuneApp {
    /// Opens the package dialog, filled in from the mod's own metadata.
    pub(super) fn package_prompt(&mut self, name: String) -> Result<Option<StatusLine>> {
        let mod_dir = self.paths.staging.join(&name);
        let info = modinfo_source(&mod_dir).unwrap_or_default();
        let text = |key: &str| info.get(key).and_then(|v| v.as_str()).map(str::to_string);
        let author = text("author").unwrap_or_default();
        let version = text("version").unwrap_or_else(|| "1.0".to_string());
        let description = text("description").unwrap_or_default();
        let bumped_version = crate::mod_engine::package::bump_version_string(&version);
        self.mods.package_mod = Some(crate::mod_engine::package::PackageMetadata {
            name,
            author,
            version: bumped_version,
            description,
            bump_version: true,
        });
        Ok(None)
    }

    /// Builds the distribution archive of a mod into the exports folder.
    pub(super) fn package_mod(&mut self, meta: PackageMetadata) -> Result<Option<StatusLine>> {
        let exports_dir = self.paths.exports.clone();
        let res = crate::mod_engine::package::package_mod(
            &self.paths.staging,
            &meta.name,
            &exports_dir,
            &meta,
        )?;
        self.mods.package_mod = None;
        let size_kb = (res.total_bytes / 1024).max(1);
        let archive_name = res
            .archive_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        self.notices = std::mem::take(&mut self.notices).push(
            Level::Success,
            "Mod Packaged",
            &format!(
                "Created archive: exports/{archive_name} ({} file(s), {size_kb} KB)",
                res.file_count,
            ),
            crate::db::now(),
            std::time::Instant::now(),
        );
        Ok(Some(StatusLine::new(
            Level::Success,
            format!("Packaged mod '{}' as exports/{archive_name}", meta.name),
        )))
    }
}

/// The metadata JSON of a mod: `modinfo.json`, or else the first JSON file of the folder
/// that has a `modinfo` object.
fn modinfo_source(mod_dir: &Path) -> Option<serde_json::Value> {
    match std::fs::read_to_string(mod_dir.join("modinfo.json")) {
        Ok(text) => serde_json::from_str(&text).ok(),
        Err(_) => scan_modinfo(mod_dir),
    }
}

/// The `modinfo` object of the first JSON file in `mod_dir` that has one.
fn scan_modinfo(mod_dir: &Path) -> Option<serde_json::Value> {
    let entries = std::fs::read_dir(mod_dir).ok()?;
    entries.flatten().find_map(|entry| {
        let path = entry.path();
        if !path.extension().is_some_and(|e| e == "json") {
            return None;
        }
        let text = std::fs::read_to_string(&path).ok()?;
        let doc: serde_json::Value = serde_json::from_str(&text).ok()?;
        doc.get("modinfo").cloned()
    })
}
