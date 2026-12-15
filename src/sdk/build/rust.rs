//! Builds a Rust project into an ASI plugin.

use super::super::ProjectType;
use super::BuildReport;
use crate::error::{PailuneError, Result};
use std::path::Path;
use std::process::Command;

/// Builds a Rust project into an ASI plugin.
pub(super) fn build_rust_asi(project_dir: &Path, name: &str, release: bool) -> Result<BuildReport> {
    let mut cmd = Command::new("cargo");
    cmd.arg("build")
        .arg("--target")
        .arg("x86_64-pc-windows-gnu");
    if release {
        cmd.arg("--release");
    }
    cmd.current_dir(project_dir);

    let output = cmd.output().map_err(|err| {
        PailuneError::Invalid(format!(
            "failed to run 'cargo': {err}. Make sure Rust and the 'x86_64-pc-windows-gnu' target are installed."
        ))
    })?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let full_log = format!("{stdout}\n{stderr}").trim().to_string();

    if !output.status.success() {
        return Err(PailuneError::Invalid(format!(
            "cargo build failed with exit code {:?}:\n{full_log}",
            output.status.code()
        )));
    }

    let profile_dir = if release { "release" } else { "debug" };
    let target_dirs = [
        project_dir
            .join("target/x86_64-pc-windows-gnu")
            .join(profile_dir),
        project_dir.join("target").join(profile_dir),
    ];

    let candidates = [
        format!("{name}.dll"),
        format!("lib{name}.dll"),
        format!("{name}.asi"),
    ];

    let mut found_binary = None;
    for dir in &target_dirs {
        for candidate in &candidates {
            let p = dir.join(candidate);
            if p.exists() {
                found_binary = Some(p);
                break;
            }
        }
        if found_binary.is_some() {
            break;
        }
    }

    let binary_path = found_binary.ok_or_else(|| {
        PailuneError::Invalid(format!(
            "compilation reported success, but output binary ({name}.dll) was not found under target/"
        ))
    })?;

    Ok(BuildReport {
        name: name.to_string(),
        mod_type: ProjectType::Asi,
        binary_path,
        output_log: full_log,
        staged_path: None,
    })
}
