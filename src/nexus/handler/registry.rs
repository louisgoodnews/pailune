//! Registers the app as the handler for Nexus links and checks the current default.

use super::DESKTOP_FILE;
use super::MIME;
use super::applications_dir;
use super::desktop_entry;
use super::own_executable;
use crate::error::IoContext;
use crate::error::{PailuneError, Result};
use std::fs;
use std::path::Path;
use std::process::Command;

/// The desktop file currently handling `nxm://`, if any.
fn current_default() -> Option<String> {
    let out = Command::new("xdg-mime")
        .args(["query", "default", MIME])
        .output()
        .ok()?;
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|s| !s.is_empty())
}

/// Whether Pailune is the current default `nxm://` handler.
pub fn is_registered() -> bool {
    if cfg!(windows) {
        return own_executable().is_ok_and(|exe| super::super::winreg::is_registered(&exe));
    }
    cfg!(target_os = "linux") && current_default().as_deref() == Some(DESKTOP_FILE)
}

/// Makes Pailune the default `nxm://` handler. Returns the handler it
/// replaced, so links for other games can be forwarded to it.
pub fn register(exe: &Path) -> Result<Option<String>> {
    if cfg!(windows) {
        return super::super::winreg::register(exe);
    }
    if !cfg!(target_os = "linux") {
        return Err(PailuneError::Invalid(
            "registering for nxm:// links is not supported on this platform yet".into(),
        ));
    }
    let previous = current_default().filter(|d| d != DESKTOP_FILE);
    let dir = applications_dir()
        .ok_or_else(|| PailuneError::Invalid("cannot locate ~/.local/share/applications".into()))?;
    fs::create_dir_all(&dir).at(&dir)?;
    let entry = dir.join(DESKTOP_FILE);
    fs::write(&entry, desktop_entry(exe)).at(&entry)?;
    let ok = Command::new("xdg-mime")
        .args(["default", DESKTOP_FILE, MIME])
        .status()
        .is_ok_and(|status| status.success());
    // Refreshing the cache is best effort; not every desktop ships the tool.
    let _ = Command::new("update-desktop-database").arg(&dir).status();
    match ok {
        true => Ok(previous),
        false => Err(PailuneError::Invalid(
            "xdg-mime failed to set the nxm handler".into(),
        )),
    }
}
