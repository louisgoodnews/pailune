//! The `doctor` command: a read-only health check of the game installation.

use super::super::ops::Report;
use crate::config::Config;
use crate::db;
use crate::doctor::{describe, scan, to_json};
use crate::error::{PailuneError, Result};
use crate::steam::{GameStatus, locate};
use rusqlite::Connection;

/// Scans the game installation against the recorded links and reports every problem found.
///
/// Fails when the game directory is not set up, because there is nothing to check.
pub fn health(conn: &Connection, config: &Config) -> Result<Report> {
    let info = locate::resolve(config);
    match locate::game_status(&info) {
        GameStatus::Ready => {}
        _ => {
            return Err(PailuneError::Invalid(
                "the game directory is not set up; set it in Settings first".into(),
            ));
        }
    }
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
