//! Exports a mod project: reads its metadata, collects its files and packages them.

use super::copy_project_files;
use super::stage_bundle;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use crate::mod_engine::package::{PackageMetadata, PackageResult, package_mod};
use std::fs;
use std::path::Path;

/// Exports a mod project (ASI or JSON) into a distribution `.zip` archive.
pub fn export_project(
    project_dir: &Path,
    output_dir: &Path,
    stage_to: Option<&Path>,
) -> Result<PackageResult> {
    if !project_dir.is_dir() {
        return Err(PailuneError::Invalid(format!(
            "project path '{}' is not a directory",
            project_dir.display()
        )));
    }

    let (mod_name, version, author, description) = read_metadata(project_dir)?;

    // Prepare staging bundle directory
    let temp_bundle = std::env::temp_dir().join(format!(
        "pailune-export-{}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    ));
    let bundle_dir = temp_bundle.join(&mod_name);
    fs::create_dir_all(&bundle_dir).at(&bundle_dir)?;

    copy_project_files(project_dir, &bundle_dir, &mod_name)?;

    // Always copy or generate README.md and modinfo.json
    let meta = PackageMetadata {
        name: mod_name.clone(),
        author,
        version,
        description,
        bump_version: false,
    };

    let readme_src = project_dir.join("README.md");
    if readme_src.is_file() {
        let _ = fs::copy(&readme_src, bundle_dir.join("README.md"));
    }

    // Package into output directory
    let res = package_mod(&temp_bundle, &mod_name, output_dir, &meta)?;

    // Optional direct staging in Pailune
    if let Some(staging_dir) = stage_to {
        stage_bundle(&bundle_dir, &mod_name, staging_dir)?;
    }

    let _ = fs::remove_dir_all(&temp_bundle);
    Ok(res)
}

/// Reads the name, version, author and description from `modinfo.json`, or
/// falls back to the folder name and defaults when the file is missing.
fn read_metadata(project_dir: &Path) -> Result<(String, String, String, String)> {
    let modinfo_path = project_dir.join("modinfo.json");
    if !modinfo_path.exists() {
        return Ok((
            project_dir
                .file_name()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Mod".into()),
            "1.0".to_string(),
            "Unknown".to_string(),
            "".to_string(),
        ));
    }
    let text = fs::read_to_string(&modinfo_path).at(&modinfo_path)?;
    let val: serde_json::Value = serde_json::from_str(&text)
        .map_err(|e| PailuneError::Invalid(format!("invalid modinfo.json: {e}")))?;
    Ok((
        val.get("name")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| project_dir.file_name().unwrap().to_str().unwrap())
            .to_string(),
        val.get("version")
            .and_then(|v| v.as_str())
            .unwrap_or("1.0")
            .to_string(),
        val.get("author")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown")
            .to_string(),
        val.get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string(),
    ))
}
