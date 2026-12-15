//! The deploy job's entry point and the full redeploy of the mod list.

use super::super::require_game;
use super::deploy_archives;
use super::position;
use super::summarise;
use crate::backup::{MetaBackup, snapshot};
use crate::db;
use crate::db::links::DbJournal;
use crate::error::{PailuneError, Result};
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity};
use crate::mod_engine::{model::ModEntry, plan};
use crate::overlay;
use crate::symlink::{deploy, undeploy};
use rusqlite::Connection;

/// Unlinks everything and links every enabled mod; shared by apply and remove.
pub(crate) fn redeploy(ctx: &JobContext, conn: &mut Connection) -> Result<String> {
    let info = ctx.steam();
    require_game(&info)?;
    if snapshot::meta_backup_state(&info) == MetaBackup::Outdated {
        return Err(PailuneError::Invalid(
            "the game was updated since the metadata backup — follow the steps in the \
             yellow banner (unlink, verify in Steam, refresh backup) before applying"
                .into(),
        ));
    }
    let mut manifest = db::links::load(conn)?;
    let mut journal = DbJournal { conn };
    undeploy::undeploy(&mut manifest, &mut journal)?;
    let store = crate::inplace::Store {
        root: ctx.paths.game_backup.clone(),
    };
    crate::inplace::revert(&info.game_dir, &store)?;
    snapshot::ensure_meta_backup(&info)?;
    let (registry, revision) = db::mods::load_with_revision(conn)?;
    let mut link_plan = plan::build(&ctx.config, &ctx.paths.staging, &registry)?;
    let mut input = overlay::collect::collect(&ctx.paths.staging, &registry)?;
    let (inplace_plan, overlay) = deploy_archives(ctx, &info, &mut input)?;
    if let Some(ip) = &inplace_plan {
        link_plan.ops.extend(ip.links.clone());
    }
    link_plan
        .ops
        .extend(overlay.iter().flat_map(|o| o.links.clone()));
    let owned = [
        ctx.paths.staging.as_path(),
        ctx.paths.overlay.as_path(),
        ctx.paths.game_backup.as_path(),
    ];
    let report = deploy::deploy(&link_plan, &owned, &mut manifest, &mut journal)?;
    db::mods::set_deployed_revision(conn, Some(revision))?;
    let enabled: Vec<&ModEntry> = registry.mods.iter().filter(|m| m.enabled).collect();
    enabled.iter().for_each(|m| {
        let msg = format!(
            "deployed ({} file(s), load position {})",
            m.file_count,
            position(&registry.mods, &m.name)
        );
        ctx.journal(
            conn,
            Event::new(Severity::Info, EventKind::Deploy, Some(&m.name), msg),
        );
    });
    let mut text = summarise(ctx, conn, EventKind::Deploy, "Applied", &report);
    let waiting = enabled.iter().filter(|m| m.paz_files > 0).count();
    if waiting > 0 && overlay.is_none() && inplace_plan.is_none() {
        text.push_str(&format!(
            " — {waiting} mod(s) contain textures, JSON patches or unplaced files that were skipped"
        ));
    }
    if let Some(ip) = &inplace_plan {
        ip.skipped.iter().for_each(|reason| {
            ctx.journal(
                conn,
                Event::new(Severity::Warn, EventKind::Deploy, None, reason.clone()),
            )
        });
        text.push_str(&format!(
            " — in-place: {} file(s) redirected in group(s) {}{}",
            ip.file_count,
            ip.groups.join(", "),
            match ip.skipped.len() {
                0 => String::new(),
                n => format!(", {n} skipped (see Log)"),
            }
        ));
    }
    if let Some(o) = &overlay {
        o.skipped.iter().for_each(|reason| {
            ctx.journal(
                conn,
                Event::new(Severity::Warn, EventKind::Deploy, None, reason.clone()),
            )
        });
        text.push_str(&format!(
            " — archive overlay: {} file(s) packed ({} replace game files) in group(s) {}{}",
            o.packed,
            o.replaced,
            o.groups.join(", "),
            match o.skipped.len() {
                0 => String::new(),
                n => format!(", {n} skipped (see Log)"),
            }
        ));
        o.patch_notes.iter().for_each(|n| {
            let severity = if n.ok { Severity::Info } else { Severity::Warn };
            ctx.journal(
                conn,
                Event::new(
                    severity,
                    EventKind::Deploy,
                    Some(&n.mod_name),
                    n.message.clone(),
                ),
            );
        });
        let failed = o.patch_notes.iter().filter(|n| !n.ok).count();
        if !o.patch_notes.is_empty() {
            text.push_str(&format!(
                " — JSON patches: {} file(s) patched{}",
                o.patch_notes.len() - failed,
                match failed {
                    0 => String::new(),
                    n => format!(", {n} with problems (see Log)"),
                }
            ));
        }
    }
    if link_plan.conflicts > 0 {
        text.push_str(&format!(
            " — {} file conflict(s), later mods won",
            link_plan.conflicts
        ));
    }
    ctx.journal(
        conn,
        Event::new(Severity::Info, EventKind::Deploy, None, text.clone()),
    );
    Ok(text)
}

/// Deploys the enabled mods (see [`redeploy`]).
pub fn apply(ctx: &JobContext) -> Result<JobOutput> {
    let mut conn = ctx.db()?;
    redeploy(ctx, &mut conn).map(JobOutput::Done)
}
