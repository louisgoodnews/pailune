//! The game-update layout report for the command line and MCP: which shipped
//! table layouts still match the installed game. Read-only.

use super::super::ops::Report;
use crate::config::Config;
use crate::steam::locate;
use crate::tables::layout_report::game_report;
use serde_json::{Value, json};

/// The layout report for the configured game, as text for people and data for
/// programs. It reads the game's archives and writes nothing.
pub(super) fn layout_report(config: &Config) -> Report {
    let info = locate::resolve(config);
    let report = game_report(&info.game_dir);
    let lines = report.entries.iter().map(|e| match e.verdict.reason() {
        None => format!("{:<11} {}", e.verdict.label(), e.table),
        Some(why) => format!("{:<11} {}: {why}", e.verdict.label(), e.table),
    });
    let text = std::iter::once(format!("layouts derived from game {}", report.game_version))
        .chain(lines)
        .collect::<Vec<_>>()
        .join("\n");
    let layouts: Vec<Value> = report
        .entries
        .iter()
        .map(|e| {
            json!({
                "table": e.table,
                "class": e.class,
                "status": e.verdict.label(),
                "reason": e.verdict.reason(),
            })
        })
        .collect();
    Report {
        text,
        data: json!({ "game_version": report.game_version, "layouts": layouts }),
    }
}
