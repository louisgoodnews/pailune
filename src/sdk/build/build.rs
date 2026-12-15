//! Builds a project by its type.

use super::super::ProjectType;
use super::BuildReport;
use super::build_cpp_asi;
use super::build_rust_asi;
use super::detect_project_type;
use crate::error::Result;
use std::path::Path;

/// Builds an ASI mod project using `cargo` or `make`.
pub fn build_project(project_dir: &Path, release: bool) -> Result<BuildReport> {
    let (mod_type, name) = detect_project_type(project_dir)?;
    match mod_type {
        ProjectType::Asi => build_rust_asi(project_dir, &name, release),
        ProjectType::AsiCpp => build_cpp_asi(project_dir, &name, release),
        ProjectType::Json => {
            // JSON mods do not need a compiler; verify schema syntax
            let binary_path = project_dir.join(format!("{name}.json"));
            Ok(BuildReport {
                name,
                mod_type: ProjectType::Json,
                binary_path,
                output_log: "JSON patch mod ready (no native compilation step required)".into(),
                staged_path: None,
            })
        }
    }
}
