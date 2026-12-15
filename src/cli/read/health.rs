//! The `doctor` command: a read-only health check of the game installation,
//! and the dry run of `doctor --repair`.

use super::super::ops::Report;
use crate::config::Config;
use crate::db;
use crate::doctor::{describe, plan, scan, to_json};
use crate::error::{PailuneError, Result};
use crate::steam::{GameStatus, SteamInfo, locate};
use rusqlite::Connection;

/// Scans the game installation against the recorded links and reports every problem found.
///
/// Fails when the game directory is not set up, because there is nothing to check.
pub fn health(conn: &Connection, config: &Config) -> Result<Report> {
    let info = installed(config)?;
    let manifest = db::links::load(conn)?;
    let findings = scan(&info, &manifest);
    let text = match findings.is_empty() {
        true => "No problems found".to_string(),
        false => format!(
            "{} problem(s) found; nothing was changed:\n{}",
            findings.len(),
            describe(&findings)
        ),
    };
    Ok(Report {
        text,
        data: to_json(&findings),
    })
}

/// Lists the repairs `doctor --repair --yes` would make. Changes nothing.
///
/// Fails when the game directory is not set up.
pub fn repair_plan(conn: &Connection, config: &Config) -> Result<Report> {
    let info = installed(config)?;
    let manifest = db::links::load(conn)?;
    let steps = plan(&scan(&info, &manifest));
    let text = match steps.is_empty() {
        true => "Nothing to repair".to_string(),
        false => format!(
            "{} repair(s) would run; nothing was changed. Repeat with --repair --yes to apply:\n{}",
            steps.len(),
            steps
                .iter()
                .map(|step| format!("- {step}"))
                .collect::<Vec<_>>()
                .join("\n")
        ),
    };
    Ok(Report {
        text,
        data: serde_json::json!(steps),
    })
}

/// The resolved game paths, once the game directory is set up.
///
/// Fails with `Invalid` when the game directory is not set up.
fn installed(config: &Config) -> Result<SteamInfo> {
    let info = locate::resolve(config);
    match locate::game_status(&info) {
        GameStatus::Ready => Ok(info),
        _ => Err(PailuneError::Invalid(
            "the game directory is not set up; set it in Settings first".into(),
        )),
    }
}
