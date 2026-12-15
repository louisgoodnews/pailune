//! Checks the installed mods for updates on Nexus, in parallel chunks.

use super::client;
use crate::db;
use crate::error::{PailuneError, Result};
use crate::jobs::JobOutput;
use crate::jobs::context::JobContext;
use crate::logging::{Event, EventKind, Severity};
use crate::mod_engine::model::NexusRef;
use crate::nexus::api::Client;
use crate::nexus::{FileSummary, updates};
use std::thread;

/// Parallel requests used by the update check.
const UPDATE_CHECK_PARALLELISM: usize = 4;

/// Result of checking one mod: `Some(label)` when a newer file exists.
fn check_one(client: &Client, origin: &NexusRef) -> Result<Option<String>> {
    let list = client.files(origin.mod_id)?;
    Ok(
        updates::latest_successor(&list.file_updates, origin.file_id)
            .map(|id| updates::describe(&list, id)),
    )
}

/// Checks a few mods concurrently, one thread each.
fn check_chunk(
    client: &Client,
    chunk: &[(String, NexusRef)],
) -> Vec<(String, Result<Option<String>>)> {
    thread::scope(|scope| {
        let handles: Vec<_> = chunk
            .iter()
            .map(|(name, origin)| (name.clone(), scope.spawn(|| check_one(client, origin))))
            .collect();
        let crashed = || Err(PailuneError::Invalid("update check crashed".into()));
        handles
            .into_iter()
            .map(|(name, handle)| (name, handle.join().unwrap_or_else(|_| crashed())))
            .collect()
    })
}

/// Follows each Nexus-installed file's update chain, several mods at a
/// time. A failing mod (hidden, deleted, rate limit) is reported on its own
/// instead of aborting the whole check.
pub fn check_updates(ctx: &JobContext) -> Result<JobOutput> {
    let client = client(ctx)?;
    let conn = ctx.db()?;
    let refs: Vec<(String, NexusRef)> = db::mods::load(&conn)?
        .mods
        .into_iter()
        .filter_map(|m| m.nexus.map(|n| (m.name, n)))
        .collect();
    let total = refs.len() as u64;
    let results: Vec<(String, Result<Option<String>>)> = refs
        .chunks(UPDATE_CHECK_PARALLELISM)
        .enumerate()
        .flat_map(|(chunk_index, chunk)| {
            ctx.progress((chunk_index * UPDATE_CHECK_PARALLELISM) as u64, Some(total));
            check_chunk(&client, chunk)
        })
        .collect();
    let journal = |name: &str, severity, message: String| {
        ctx.journal(
            &conn,
            Event::new(severity, EventKind::Update, Some(name), message),
        );
    };
    let (outdated, failed) =
        results
            .into_iter()
            .fold(
                (Vec::new(), 0),
                |(mut outdated, failed), (name, result)| match result {
                    Ok(Some(label)) => {
                        journal(&name, Severity::Info, format!("update available: {label}"));
                        outdated.push((name, label));
                        (outdated, failed)
                    }
                    Ok(None) => (outdated, failed),
                    Err(err) => {
                        journal(&name, Severity::Warn, format!("update check failed: {err}"));
                        (outdated, failed + 1)
                    }
                },
            );
    Ok(JobOutput::Updates { outdated, failed })
}

/// Names and size of one file, shown before an `nxm://` download starts.
pub fn describe_file(ctx: &JobContext, mod_id: u64, file_id: u64) -> Result<JobOutput> {
    let client = client(ctx)?;
    let info = client.mod_info(mod_id)?;
    let file = client
        .files(mod_id)?
        .files
        .into_iter()
        .find(|f| f.file_id == file_id);
    Ok(JobOutput::Described(FileSummary {
        mod_id,
        file_id,
        mod_name: info.name,
        file_name: file
            .as_ref()
            .map_or_else(|| format!("file {file_id}"), |f| f.name.clone()),
        version: file.as_ref().map(|f| f.version.clone()).unwrap_or_default(),
        size_kb: file.map_or(0, |f| f.size_kb),
    }))
}
