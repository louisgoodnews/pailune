//! Removes a staged mod, and restores or purges the deleted ones.

use super::super::deploy::redeploy;
use crate::db;
use crate::error::{PailuneError, Result};
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity, journal};
use crate::mod_engine::{registry, trash};

/// Deletes a staged mod, redeploying first if links point into it.
pub fn remove(ctx: &JobContext, name: &str) -> Result<JobOutput> {
    let mut conn = ctx.db()?;
    let entry = db::mods::load(&conn)?
        .mods
        .into_iter()
        .find(|m| m.name == name)
        .ok_or_else(|| PailuneError::Invalid(format!("no mod named '{name}'")))?;
    // Decide by what is actually linked, not by the (possibly changed) flag.
    let mod_dir = ctx.paths.staging.join(name);
    let deployed = db::links::load(&conn)?
        .links
        .iter()
        .any(|l| l.source.starts_with(&mod_dir));
    if deployed {
        super::super::require_game(&ctx.steam())?;
    }
    // Drop the mod from the registry first so a redeploy no longer links it.
    db::mods::update(&mut conn, |r| Ok(registry::without(r, name)))?;
    let redeployed = match deployed {
        true => Some(redeploy(ctx, &mut conn)?),
        false => None,
    };
    // Recoverable: the folder moves to the trash with its metadata.
    trash::move_to_trash(&ctx.paths.staging, &ctx.paths.trash, &entry, db::now())?;
    trash::prune(&ctx.paths.trash, ctx.config.mods.trash_keep)?;
    ctx.journal(
        &conn,
        Event::new(
            Severity::Info,
            EventKind::Remove,
            Some(name),
            "moved to the trash",
        ),
    );
    crate::logging::journal::retire_mod_log(&ctx.paths.mod_logs, name);
    Ok(JobOutput::Done(match redeployed {
        Some(text) => format!("Deleted '{name}' (restorable); {text}"),
        None => format!("Deleted '{name}' (restorable)"),
    }))
}

/// Brings a deleted mod back from the trash with its metadata (origin,
/// variant); it returns disabled at the end of the load order.
pub fn restore_deleted(ctx: &JobContext, id: &str) -> Result<JobOutput> {
    let (name, item) = trash::restore(&ctx.paths.trash, &ctx.paths.staging, id)?;
    let mut conn = ctx.db()?;
    let scan = registry::scan(&ctx.paths.staging)?;
    let now = db::now();
    db::mods::update(&mut conn, |r| {
        Ok(registry::with_variant(
            &registry::merge(r, &scan, now),
            &name,
            item.variant.clone(),
        ))
    })?;
    db::mods::record_install(&conn, &name, &item.source, item.nexus.as_ref(), now)?;
    ctx.journal(
        &conn,
        Event::new(
            Severity::Info,
            EventKind::Install,
            Some(&name),
            "restored from the trash",
        ),
    );
    Ok(JobOutput::Done(format!(
        "Restored '{name}' — enable it and press Apply"
    )))
}

/// Deletes a trashed mod for good.
pub fn purge_deleted(ctx: &JobContext, id: &str) -> Result<JobOutput> {
    trash::purge(&ctx.paths.trash, id)?;
    Ok(JobOutput::Done("Deleted permanently".into()))
}
