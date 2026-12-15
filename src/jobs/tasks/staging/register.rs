//! Registers a staged mod and imports mod files into the staging folder.

use super::super::deploy::redeploy;
use crate::db;
use crate::error::Result;
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity, journal};
use crate::mod_engine::model::NexusRef;
use crate::mod_engine::{info, install, registry};
use std::path::Path;

/// Registers a freshly staged mod and writes its install log.
pub(super) fn register(
    ctx: &JobContext,
    name: &str,
    source: &str,
    nexus: Option<&NexusRef>,
    updated: bool,
) -> Result<String> {
    let mut conn = ctx.db()?;
    let now = db::now();
    // Walk the files before taking the write lock (A-20).
    let scan = registry::scan(&ctx.paths.staging)?;
    let enable = ctx.config.mods.enable_new && !updated;
    db::mods::update(&mut conn, |r| {
        let merged = registry::merge(r, &scan, now);
        Ok(match enable {
            true => registry::with_enabled(&merged, name, true),
            false => merged,
        })
    })?;
    db::mods::record_install(&conn, name, source, nexus, now)?;
    let details = info::details(&ctx.paths.staging.join(name), None)?;
    let lines: Vec<String> = details
        .files
        .iter()
        .map(|f| {
            format!(
                "{} ({} bytes, {})",
                f.rel.display(),
                f.bytes,
                f.placement.note()
            )
        })
        .collect();
    let (kind, verb) = if updated {
        (EventKind::Update, "updated")
    } else {
        (EventKind::Install, "installed")
    };
    let message = format!(
        "{verb} from {source}: {} file(s), {} bytes",
        details.files.len(),
        details.total_bytes
    );
    ctx.journal(&conn, Event::new(Severity::Info, kind, Some(name), message));
    journal::mod_detail(&ctx.paths.mod_logs, name, "  files:", &lines)?;
    let enabled = db::mods::load(&conn)?
        .mods
        .iter()
        .any(|m| m.name == name && m.enabled);
    Ok(match (updated, enabled) {
        (true, true) => format!("Updated '{name}' — press Apply to redeploy"),
        (true, false) => format!("Updated '{name}'"),
        (false, _) => format!("Installed '{name}' — enable it and press Apply"),
    })
}

/// Stages a file, archive or folder; `replace` updates an existing mod.
pub fn import(ctx: &JobContext, source: &Path, replace: Option<String>) -> Result<JobOutput> {
    let name = match &replace {
        // Replacing a possibly deployed mod must not race a deployment.
        Some(existing) => {
            let _guard = ctx.lock_game();
            install::import_as(source, &ctx.paths.staging, existing, true)?
        }
        None => install::import(source, &ctx.paths.staging)?,
    };
    let source_text = source.display().to_string();
    register(ctx, &name, &source_text, None, replace.is_some()).map(JobOutput::Done)
}
