//! Forwards a Nexus link to the running app.

use super::desktop_dirs;
use super::expand_exec;
use super::split_exec;
use crate::error::{PailuneError, Result};
use std::fs;
use std::process::Command;

/// Passes `url` to the desktop handler `desktop_file` (e.g. MO2 or Vortex).
pub fn forward(desktop_file: &str, url: &str) -> Result<()> {
    if cfg!(windows) {
        return super::super::winreg::forward(desktop_file, url);
    }
    let text = desktop_dirs()
        .iter()
        .find_map(|dir| fs::read_to_string(dir.join(desktop_file)).ok())
        .ok_or_else(|| {
            PailuneError::Invalid(format!("previous nxm handler {desktop_file} not found"))
        })?;
    let exec = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("Exec="))
        .ok_or_else(|| PailuneError::Invalid(format!("{desktop_file} has no Exec line")))?;
    let argv = expand_exec(split_exec(exec), url);
    let (program, rest) = argv
        .split_first()
        .ok_or_else(|| PailuneError::Invalid("empty Exec line".into()))?;
    let mut command = Command::new(program);
    command.args(rest);
    crate::launch::run::spawn(command)
        .map_err(|e| PailuneError::Invalid(format!("could not start {program}: {e}")))
}
