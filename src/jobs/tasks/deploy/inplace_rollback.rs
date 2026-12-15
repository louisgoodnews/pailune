//! Rolls the game back to a recorded in-place version: exclusive, and only after confirmation.

use super::super::require_game;
use crate::db;
use crate::db::links::DbJournal;
use crate::error::{PailuneError, Result};
use crate::inplace::{Store, rollback};
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity};
use crate::mod_engine::plan::LinkPlan;
use crate::symlink::deploy;

/// Fails unless the user confirmed the rollback; the job never runs unconfirmed.
pub(super) fn require_confirmed(confirmed: bool) -> Result<()> {
    match confirmed {
        true => Ok(()),
        false => Err(PailuneError::Invalid(
            "the rollback needs confirmation before it runs".into(),
        )),
    }
}

/// Restores in-place version `number` and links its archives. Nothing may be deployed first.
pub fn rollback_inplace(ctx: &JobContext, number: u32, confirmed: bool) -> Result<JobOutput> {
    require_confirmed(confirmed)?;
    let conn = ctx.db()?;
    let info = ctx.steam();
    require_game(&info)?;
    if !db::links::load(&conn)?.links.is_empty() {
        return Err(PailuneError::Invalid(
            "unlink all mods before rolling back an in-place version".into(),
        ));
    }
    let store = Store {
        root: ctx.paths.game_backup.clone(),
    };
    let ops = rollback(&info.game_dir, &store, number)?;
    let count = ops.len();
    let plan = LinkPlan { ops, conflicts: 0 };
    let owned = [
        ctx.paths.staging.as_path(),
        ctx.paths.overlay.as_path(),
        ctx.paths.game_backup.as_path(),
    ];
    let mut manifest = db::links::load(&conn)?;
    deploy::deploy(&plan, &owned, &mut manifest, &mut DbJournal { conn: &conn })?;
    db::mods::set_deployed_revision(&conn, None)?;
    let text = format!("Rolled back to in-place version {number} ({count} archive link(s))");
    ctx.journal(
        &conn,
        Event::new(Severity::Info, EventKind::Deploy, None, text.clone()),
    );
    Ok(JobOutput::Done(text))
}
