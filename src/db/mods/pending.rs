//! Finds the mods waiting to be deployed and records a new install.

use super::DEPLOYED_KEY;
use super::REVISION_KEY;
use super::bump_revision;
use super::revision;
use crate::error::Result;
use crate::mod_engine::model::{NexusRef, Registry};
use rusqlite::{Connection, params};

/// Whether the game directory lags behind the registry.
///
/// Nothing is pending when no mod is enabled and nothing is linked.
pub fn pending(conn: &Connection, registry: &Registry, links: usize) -> Result<bool> {
    let current = revision(conn, REVISION_KEY)?.unwrap_or(0);
    let deployed = revision(conn, DEPLOYED_KEY)?;
    let idle = links == 0 && registry.mods.iter().all(|m| !m.enabled);
    Ok(!idle && deployed != Some(current))
}

/// Records where a (re)installed mod came from.
pub fn record_install(
    conn: &Connection,
    name: &str,
    source: &str,
    nexus: Option<&NexusRef>,
    at: i64,
) -> Result<()> {
    conn.execute(
        "UPDATE mods SET source = ?2, installed_at = ?3, nexus_mod_id = ?4,
                         nexus_file_id = ?5, nexus_version = ?6 WHERE name = ?1",
        params![
            name,
            source,
            at,
            nexus.map(|n| n.mod_id as i64),
            nexus.map(|n| n.file_id as i64),
            nexus.map(|n| n.version.clone()),
        ],
    )?;
    // New files of an installed mod need a redeploy even if the list is unchanged.
    bump_revision(conn)
}
