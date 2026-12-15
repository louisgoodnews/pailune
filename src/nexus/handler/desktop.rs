//! Desktop entry files: their names, folders and contents, and the executable they start.

use super::escape_exec_arg;
use crate::error::{PailuneError, Result};
use std::path::{Path, PathBuf};

/// Desktop entry file name used for the registration.
pub const DESKTOP_FILE: &str = "pailune-nxm.desktop";

/// MIME type desktops use for `nxm://` links.
pub(super) const MIME: &str = "x-scheme-handler/nxm";

/// `~/.local/share/applications`.
pub(super) fn applications_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.data_dir().join("applications"))
}

/// The program the desktop should start for links: the AppImage file when
/// running from one (its mount point changes every start), else this binary.
pub fn own_executable() -> Result<PathBuf> {
    pick_executable(std::env::var_os("APPIMAGE"), std::env::current_exe())
}

/// Prefers an existing AppImage file over the running binary.
pub(super) fn pick_executable(
    appimage: Option<std::ffi::OsString>,
    current: std::io::Result<PathBuf>,
) -> Result<PathBuf> {
    match appimage.map(PathBuf::from).filter(|p| p.is_file()) {
        Some(image) => Ok(image),
        None => current.map_err(|e| PailuneError::Invalid(e.to_string())),
    }
}

/// Contents of the `.desktop` entry launching `exe` with the link.
pub(super) fn desktop_entry(exe: &Path) -> String {
    format!(
        "[Desktop Entry]\nType=Application\nName=Pailune\n\
         Comment=Crimson Desert mod manager (nxm:// handler)\n\
         Exec={} %u\nTerminal=false\nNoDisplay=true\nMimeType={MIME};\n",
        escape_exec_arg(&exe.display().to_string())
    )
}

/// Directories searched for `.desktop` files, most specific first.
pub(super) fn desktop_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_default();
    let data_home =
        std::env::var_os("XDG_DATA_HOME").map_or_else(|| home.join(".local/share"), PathBuf::from);
    let data_dirs =
        std::env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    std::iter::once(data_home)
        .chain(data_dirs.split(':').map(PathBuf::from))
        .chain([
            home.join(".local/share/flatpak/exports/share"),
            PathBuf::from("/var/lib/flatpak/exports/share"),
        ])
        .map(|d| d.join("applications"))
        .collect()
}
