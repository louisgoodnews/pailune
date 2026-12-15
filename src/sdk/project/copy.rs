//! Copies a project's files into the export bundle, by the project type.

use super::copy_asi_files;
use crate::error::Result;
use std::fs;
use std::path::Path;

/// Whether a project is an ASI project: it has a Cargo, Make or CMake file.
fn is_asi_project(project_dir: &Path) -> bool {
    project_dir.join("Cargo.toml").exists()
        || project_dir.join("Makefile").exists()
        || project_dir.join("CMakeLists.txt").exists()
}

/// Copies the files of a project into the bundle, by its type.
pub(super) fn copy_project_files(
    project_dir: &Path,
    bundle_dir: &Path,
    mod_name: &str,
) -> Result<()> {
    if is_asi_project(project_dir) {
        return copy_asi_files(project_dir, bundle_dir, mod_name);
    }
    copy_json_files(project_dir, bundle_dir);
    Ok(())
}

/// Copies every `.json` file of a JSON project into the bundle.
fn copy_json_files(project_dir: &Path, bundle_dir: &Path) {
    let Ok(entries) = fs::read_dir(project_dir) else {
        return;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        if p.is_file() && p.extension().is_some_and(|e| e == "json") {
            let file_name = p.file_name().unwrap();
            let _ = fs::copy(&p, bundle_dir.join(file_name));
        }
    }
}
