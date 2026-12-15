//! The build report, and detecting a project's type and name from its files.

use super::super::ProjectType;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::{Path, PathBuf};

/// Report returned after building an ASI mod project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BuildReport {
    /// Name of the mod.
    pub name: String,
    /// Detected project type.
    pub mod_type: ProjectType,
    /// Absolute path to the compiled binary (`.dll` or `.asi`).
    pub binary_path: PathBuf,
    /// Compiler stdout and stderr log.
    pub output_log: String,
    /// Optional path in Pailune staging if staging was performed.
    pub staged_path: Option<PathBuf>,
}

/// Detects the project type of `project_dir`.
pub fn detect_project_type(project_dir: &Path) -> Result<(ProjectType, String)> {
    if project_dir.join("Cargo.toml").exists() {
        let name =
            read_cargo_pkg_name(project_dir).unwrap_or_else(|| project_name_from_dir(project_dir));
        Ok((ProjectType::Asi, name))
    } else if project_dir.join("Makefile").exists() {
        let name =
            read_modinfo_name(project_dir).unwrap_or_else(|| project_name_from_dir(project_dir));
        Ok((ProjectType::AsiCpp, name))
    } else if project_dir.join("modinfo.json").exists() {
        let name =
            read_modinfo_name(project_dir).unwrap_or_else(|| project_name_from_dir(project_dir));
        Ok((ProjectType::Json, name))
    } else {
        Err(PailuneError::Invalid(format!(
            "{} does not contain a recognized Cargo.toml, Makefile, or modinfo.json",
            project_dir.display()
        )))
    }
}

/// The project name taken from its folder name.
pub(super) fn project_name_from_dir(dir: &Path) -> String {
    dir.file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "unnamed_mod".into())
}

/// The package name read from a Cargo manifest.
pub(super) fn read_cargo_pkg_name(dir: &Path) -> Option<String> {
    let content = fs::read_to_string(dir.join("Cargo.toml")).ok()?;
    for line in content.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("name =") {
            let name = rest.trim().trim_matches('"').trim_matches('\'');
            if !name.is_empty() {
                return Some(name.to_string());
            }
        }
    }
    None
}

/// The mod name read from its mod info file.
pub(super) fn read_modinfo_name(dir: &Path) -> Option<String> {
    let content = fs::read_to_string(dir.join("modinfo.json")).ok()?;
    let val: serde_json::Value = serde_json::from_str(&content).ok()?;
    val.get("name")
        .and_then(|v| v.as_str())
        .map(ToString::to_string)
}
