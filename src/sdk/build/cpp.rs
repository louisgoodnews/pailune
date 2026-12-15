//! Builds a C++ project into an ASI plugin.

use super::super::ProjectType;
use super::BuildReport;
use crate::error::{PailuneError, Result};
use std::path::Path;
use std::process::Command;

/// Builds a C++ project into an ASI plugin.
pub(super) fn build_cpp_asi(project_dir: &Path, name: &str, _release: bool) -> Result<BuildReport> {
    let mut cmd = Command::new("make");
    cmd.current_dir(project_dir);

    let output = cmd.output().map_err(|err| {
        PailuneError::Invalid(format!(
            "failed to run 'make': {err}. Make sure 'make' and MinGW 'x86_64-w64-mingw32-g++' are installed."
        ))
    })?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let full_log = format!("{stdout}\n{stderr}").trim().to_string();

    if !output.status.success() {
        return Err(PailuneError::Invalid(format!(
            "make failed with exit code {:?}:\n{full_log}",
            output.status.code()
        )));
    }

    let search_paths = [
        project_dir.join("build").join(format!("{name}.asi")),
        project_dir.join("build").join(format!("{name}.dll")),
        project_dir.join(format!("{name}.asi")),
        project_dir.join(format!("{name}.dll")),
    ];

    let binary_path = search_paths
        .into_iter()
        .find(|p| p.exists())
        .ok_or_else(|| {
            PailuneError::Invalid(format!(
                "make reported success, but output binary ({name}.asi) was not found in build/"
            ))
        })?;

    Ok(BuildReport {
        name: name.to_string(),
        mod_type: ProjectType::AsiCpp,
        binary_path,
        output_log: full_log,
        staged_path: None,
    })
}
