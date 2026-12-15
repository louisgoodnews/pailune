//! Runs `doctor --repair --yes` on the engine. It takes the same instance lock,
//! journal and unlink rules as the window's unlink, and refuses while the game runs.

use super::super::ops::Report;
use crate::db;
use crate::db::links::DbJournal;
use crate::doctor::{Finding, PapgtOutcome, confirm, repair, scan};
use crate::error::Result;
use crate::jobs::tasks::require_game;
use crate::logging::{Event, EventKind, Severity, journal};
use crate::steam::locate;
use crate::ui::PailuneApp;

/// Repairs the findings `doctor` can repair, through the journal. Refused
/// unless `confirmed` (the `--yes` flag). Logs the repair in the mod journal.
pub(super) fn doctor_repair(app: &PailuneApp, confirmed: bool) -> Result<Report> {
    let token = confirm(confirmed)?;
    let info = locate::resolve(&app.config);
    require_game(&info)?;
    let mut manifest = db::links::load(&app.conn)?;
    let findings = scan(&info, &manifest);
    let outcome = repair(
        &info,
        &mut manifest,
        &mut DbJournal { conn: &app.conn },
        &findings,
        token,
    )?;
    let unlinked = outcome.links.linked;
    if unlinked > 0 {
        // The links are gone, so the deployment no longer matches the mod list.
        db::mods::set_deployed_revision(&app.conn, None)?;
    }
    let papgt = match &outcome.papgt {
        PapgtOutcome::Untouched => String::new(),
        PapgtOutcome::Restored => "; 0.papgt restored".into(),
        PapgtOutcome::Skipped(reason) => format!("; 0.papgt left as it is: {reason}"),
    };
    let text = format!("Repaired: {unlinked} orphan link(s) unlinked{papgt}");
    journal::record(
        &app.conn,
        &app.paths.mod_logs,
        &Event::new(Severity::Info, EventKind::Unlink, None, text.clone()),
    );
    let orphans = findings
        .iter()
        .filter(|finding| matches!(finding, Finding::OrphanLink { .. }))
        .count();
    Ok(Report {
        text,
        data: serde_json::json!({ "unlinked": unlinked, "orphans_found": orphans }),
    })
}
