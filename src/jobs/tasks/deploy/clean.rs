//! Cleans up around a deploy: unlinks files, clears the slate, restores overlays and refreshes the backup.

use super::super::require_game;
use super::summarise;
use crate::backup::{reset, snapshot};
use crate::db;
use crate::db::links::DbJournal;
use crate::error::{PailuneError, Result};
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity};
use crate::symlink::undeploy;

/// Removes every deployed link and restores shadowed originals.
pub fn unlink_all(ctx: &JobContext) -> Result<JobOutput> {
    let conn = ctx.db()?;
    require_game(&ctx.steam())?;
    let mut manifest = db::links::load(&conn)?;
    let report = undeploy::undeploy(&mut manifest, &mut DbJournal { conn: &conn })?;
    db::mods::set_deployed_revision(&conn, None)?;
    let store = crate::inplace::Store {
        root: ctx.paths.game_backup.clone(),
    };
    crate::inplace::revert(&ctx.steam().game_dir, &store)?;
    let text = summarise(ctx, &conn, EventKind::Unlink, "Unlinked", &report);
    ctx.journal(
        &conn,
        Event::new(Severity::Info, EventKind::Unlink, None, text.clone()),
    );
    Ok(JobOutput::Done(text))
}

/// Returns the game to vanilla and disables every mod.
pub fn clean_slate(ctx: &JobContext) -> Result<JobOutput> {
    let mut conn = ctx.db()?;
    let info = ctx.steam();
    require_game(&info)?;
    let mut manifest = db::links::load(&conn)?;
    let report = reset::clean_slate(&info, &mut manifest, &mut DbJournal { conn: &conn })?;
    let store = crate::inplace::Store {
        root: ctx.paths.game_backup.clone(),
    };
    crate::inplace::revert(&info.game_dir, &store)?;
    db::mods::update(&mut conn, |r| {
        Ok(crate::mod_engine::registry::with_all(r, false))
    })?;
    // Nothing is enabled and nothing is linked: the deployment is current.
    let (_, revision) = db::mods::load_with_revision(&conn)?;
    db::mods::set_deployed_revision(&conn, Some(revision))?;
    let text = summarise(
        ctx,
        &conn,
        EventKind::Reset,
        "Clean slate restored",
        &report,
    );
    ctx.journal(
        &conn,
        Event::new(Severity::Info, EventKind::Reset, None, text.clone()),
    );
    Ok(JobOutput::Done(text))
}

/// Moves archive folders set aside by Clean Slate back into place.
pub fn restore_overlays(ctx: &JobContext) -> Result<JobOutput> {
    let conn = ctx.db()?;
    let n = reset::restore_overlays(&ctx.steam())?;
    let text = format!("Restored {n} overlay folder(s)");
    ctx.journal(
        &conn,
        Event::new(Severity::Info, EventKind::Backup, None, text.clone()),
    );
    Ok(JobOutput::Done(text))
}

/// Re-snapshots `meta/` to `.bak` (only while nothing is deployed).
pub fn refresh_backup(ctx: &JobContext) -> Result<JobOutput> {
    let conn = ctx.db()?;
    let info = ctx.steam();
    require_game(&info)?;
    if !db::links::load(&conn)?.links.is_empty() {
        return Err(PailuneError::Invalid(
            "unlink all mods before refreshing the backup".into(),
        ));
    }
    let n = snapshot::refresh_meta_backup(&info)?;
    let text = format!("Backed up {n} metadata file(s)");
    ctx.journal(
        &conn,
        Event::new(Severity::Info, EventKind::Backup, None, text.clone()),
    );
    Ok(JobOutput::Done(text))
}
