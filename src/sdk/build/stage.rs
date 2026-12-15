//! Stages a built project into the mod folder.

use super::project_name_from_dir;
use super::read_cargo_pkg_name;
use super::read_modinfo_name;
use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// Copies the compiled mod binary and metadata into Pailune's staging folder.
pub fn stage_built_project(
    project_dir: &Path,
    binary_path: &Path,
    staging_dir: &Path,
) -> Result<PathBuf> {
    let name = read_cargo_pkg_name(project_dir)
        .or_else(|| read_modinfo_name(project_dir))
        .unwrap_or_else(|| project_name_from_dir(project_dir));

    let mod_root = staging_dir.join(&name);
    let bin64 = mod_root.join("bin64");
    fs::create_dir_all(&bin64).at(&bin64)?;

    // 1. Copy binary as bin64/<name>.asi
    let target_asi = bin64.join(format!("{name}.asi"));
    fs::copy(binary_path, &target_asi).at(&target_asi)?;

    // 2. Copy config.ini if present
    let config_ini = project_dir.join("config.ini");
    if config_ini.exists() {
        let target_ini = bin64.join(format!("{name}.ini"));
        let _ = fs::copy(&config_ini, &target_ini);
    }

    // 3. Copy modinfo.json if present
    let modinfo = project_dir.join("modinfo.json");
    if modinfo.exists() {
        let _ = fs::copy(&modinfo, mod_root.join("modinfo.json"));
    } else {
        let generated = serde_json::json!({
            "name": name,
            "version": "1.0",
            "type": "asi",
            "description": "Compiled with Pailune Modding SDK"
        });
        let _ = fs::write(
            mod_root.join("modinfo.json"),
            serde_json::to_string_pretty(&generated).unwrap_or_default(),
        );
    }

    // 4. Copy README.md if present
    let readme = project_dir.join("README.md");
    if readme.exists() {
        let _ = fs::copy(&readme, mod_root.join("README.md"));
    }

    Ok(mod_root)
}
