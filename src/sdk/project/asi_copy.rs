//! Copies an ASI project's built binary, or a notice, and its config into the bundle.

use crate::error::IoContext;
use crate::error::Result;
use std::fs;
use std::path::{Path, PathBuf};

/// Copies a copy of the built `.asi` binary (or a notice when it is not built) and the config.
pub(super) fn copy_asi_files(project_dir: &Path, bundle_dir: &Path, mod_name: &str) -> Result<()> {
    let clean_name = crate::mod_engine::install::sanitize_name(mod_name);
    match find_binary(project_dir, &clean_name) {
        Some(bin_path) => {
            let target_bin = bundle_dir.join(format!("{clean_name}.asi"));
            fs::copy(&bin_path, &target_bin).at(&target_bin)?;
        }
        None => {
            // Include source or placeholder
            let notice_p = bundle_dir.join(format!("{clean_name}.asi.txt"));
            fs::write(
                &notice_p,
                "Binary not yet compiled. Build with: cargo build --release --target x86_64-pc-windows-gnu\n",
            )
            .at(&notice_p)?;
        }
    }

    // Copy config.ini if exists
    let ini_path = project_dir.join("config.ini");
    if ini_path.is_file() {
        let _ = fs::copy(&ini_path, bundle_dir.join("config.ini"));
    }
    Ok(())
}

/// The first built binary of an ASI project that exists, in the order the build tools write them.
fn find_binary(project_dir: &Path, clean_name: &str) -> Option<PathBuf> {
    let candidates = [
        project_dir.join("build").join(format!("{clean_name}.asi")),
        project_dir.join("build").join(format!("{clean_name}.dll")),
        project_dir
            .join("target/x86_64-pc-windows-gnu/release")
            .join(format!("{clean_name}.dll")),
        project_dir
            .join("target/x86_64-pc-windows-gnu/release")
            .join(format!("{clean_name}.asi")),
        project_dir
            .join("target/release")
            .join(format!("{clean_name}.dll")),
        project_dir
            .join("target/release")
            .join(format!("{clean_name}.asi")),
        project_dir.join(format!("{clean_name}.asi")),
        project_dir.join(format!("{clean_name}.dll")),
    ];
    candidates.into_iter().find(|c| c.is_file())
}
