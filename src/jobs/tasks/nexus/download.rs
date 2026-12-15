//! Fetches and downloads mods and collections from Nexus.

use super::super::staging::register;
use super::client;
use super::nexus_client;
use crate::db;
use crate::error::Result;
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity};
use crate::mod_engine::install;
use crate::mod_engine::model::NexusRef;
use crate::nexus::download::{DownloadJob, Integrity};
use crate::nexus::key;
use std::fs;

/// Fetches a mod page and its files.
pub fn fetch_mod(ctx: &JobContext, mod_id: u64) -> Result<JobOutput> {
    let client = client(ctx)?;
    let info = client.mod_info(mod_id)?;
    Ok(JobOutput::Mod(info, client.files(mod_id)?.files))
}

/// Picks a staging name that does not clash with unrelated mods.
fn staging_name(ctx: &JobContext, job: &DownloadJob, mod_name: &str) -> (String, bool) {
    match &job.replace {
        Some(existing) => (existing.clone(), true),
        None => {
            let base = install::sanitize_name(mod_name);
            match ctx.paths.staging.join(&base).exists() {
                false => (base, false),
                true => (format!("{base} ({})", job.file_id), false),
            }
        }
    }
}

/// Downloads a Nexus file and stages it (replacing an existing mod for
/// updates), recording its origin and collection membership.
pub fn download(ctx: &JobContext, job: &DownloadJob) -> Result<JobOutput> {
    let client = client(ctx)?;
    let fetched =
        crate::nexus::download::fetch(&client, job, &ctx.paths.downloads, &|done, total| {
            ctx.progress(done, total)
        })?;
    let (name, replace) = staging_name(ctx, job, &fetched.info.name);
    let staged = match replace {
        true => {
            let _guard = ctx.lock_game();
            install::import_as(&fetched.archive, &ctx.paths.staging, &name, true)
        }
        false => install::import_as(&fetched.archive, &ctx.paths.staging, &name, false),
    };
    let _ = fs::remove_file(&fetched.archive);
    let name = staged?;
    let reference = NexusRef {
        mod_id: job.mod_id,
        file_id: job.file_id,
        version: fetched.info.version.clone(),
    };
    let source = format!(
        "nexus:{}/mods/{}/files/{} ({})",
        ctx.config.nexus.domain, job.mod_id, job.file_id, fetched.file.file_name
    );
    let integrity = match fetched.integrity {
        Integrity::Verified => "MD5 verified",
        Integrity::Unverified => "size checked; MD5 unknown to Nexus",
    };
    let source = format!("{source} [{integrity}]");
    let message = register(ctx, &name, &source, Some(&reference), replace)?;
    if let Some(slug) = &job.collection {
        let conn = ctx.db()?;
        db::collections::link_member(&conn, slug, job.mod_id, job.file_id, &name)?;
        let event = Event::new(
            Severity::Info,
            EventKind::Install,
            Some(&name),
            format!("member of collection {slug}"),
        );
        ctx.journal(&conn, event);
    }
    Ok(JobOutput::Done(message))
}

/// Fetches a collection revision from the v2 GraphQL API.
pub fn fetch_collection(ctx: &JobContext, slug: &str, revision: Option<u32>) -> Result<JobOutput> {
    // Collection listings are public; a key is sent when one is stored.
    let key = key::load(&ctx.paths.nexus_key).unwrap_or_default();
    nexus_client(ctx, &key)
        .collection(slug, revision)
        .map(JobOutput::Collection)
}
