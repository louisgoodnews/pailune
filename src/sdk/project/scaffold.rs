//! Scaffolds a new mod project: checks the target, creates its folder and writes its files by type.

use super::ProjectConfig;
use super::ProjectType;
use super::ScaffoldReport;
use super::scaffold_asi;
use super::scaffold_asicpp;
use super::scaffold_json;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;

/// Scaffolds a new mod project at `cfg.target_dir.join(&cfg.name)`.
pub fn scaffold_project(cfg: &ProjectConfig) -> Result<ScaffoldReport> {
    let clean_name = crate::mod_engine::install::sanitize_name(&cfg.name);
    if clean_name.is_empty() {
        return Err(PailuneError::Invalid("project name cannot be empty".into()));
    }

    let project_dir = cfg.target_dir.join(&clean_name);
    if project_dir.exists() {
        return Err(PailuneError::Invalid(format!(
            "destination directory already exists: {}",
            project_dir.display()
        )));
    }

    fs::create_dir_all(&project_dir).at(&project_dir)?;
    let mut files_created = Vec::new();

    let version_str = match cfg.version.trim().is_empty() {
        true => "1.0",
        false => cfg.version.trim(),
    };
    let author_str = match cfg.author.trim().is_empty() {
        true => "Unknown",
        false => cfg.author.trim(),
    };
    let desc_str = cfg.description.trim();

    match cfg.mod_type {
        ProjectType::Asi => scaffold_asi(
            &project_dir,
            &clean_name,
            version_str,
            author_str,
            desc_str,
            &mut files_created,
        )?,
        ProjectType::AsiCpp => scaffold_asicpp(
            &project_dir,
            &clean_name,
            version_str,
            author_str,
            desc_str,
            &mut files_created,
        )?,
        ProjectType::Json => scaffold_json(
            &project_dir,
            &clean_name,
            version_str,
            author_str,
            desc_str,
            &mut files_created,
        )?,
    }

    Ok(ScaffoldReport {
        project_dir,
        files_created,
        mod_type: cfg.mod_type,
    })
}
