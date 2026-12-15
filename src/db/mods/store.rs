//! Loads, writes and updates the stored mod entries.

use super::bump_revision;
use super::entry_from_row;
use super::kind_to_str;
use crate::error::Result;
use crate::mod_engine::model::Registry;
use rusqlite::{Connection, TransactionBehavior, params};

/// Loads all mods in load order.
pub fn load(conn: &Connection) -> Result<Registry> {
    let mut stmt = conn.prepare("SELECT * FROM mods ORDER BY position")?;
    let mods = stmt
        .query_map([], entry_from_row)?
        .collect::<rusqlite::Result<_>>()?;
    Ok(Registry { mods })
}

/// Writes `registry` over the whole table (order = position).
fn write(conn: &Connection, registry: &Registry) -> Result<()> {
    conn.execute("DELETE FROM mods", [])?;
    registry
        .mods
        .iter()
        .enumerate()
        .try_for_each(|(position, m)| {
            conn.execute(
                "INSERT INTO mods (name, position, enabled, kind, file_count, installed_at, source,
                               nexus_mod_id, nexus_file_id, nexus_version, paz_files, variant)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    m.name,
                    position as i64,
                    m.enabled,
                    kind_to_str(m.kind),
                    m.file_count as i64,
                    m.installed_at,
                    m.source,
                    m.nexus.as_ref().map(|n| n.mod_id as i64),
                    m.nexus.as_ref().map(|n| n.file_id as i64),
                    m.nexus.as_ref().map(|n| n.version.clone()),
                    m.paz_files as i64,
                    m.variant,
                ],
            )
            .map(|_| ())
        })?;
    Ok(())
}

/// Atomically transforms the registry: read, apply `f`, write back.
///
/// `BEGIN IMMEDIATE` serialises concurrent writers (UI and jobs), so no
/// update is lost when several of them change the mod list at once.
pub fn update(
    conn: &mut Connection,
    f: impl FnOnce(&Registry) -> Result<Registry>,
) -> Result<Registry> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let current = load(&tx)?;
    let next = f(&current)?;
    if next != current {
        write(&tx, &next)?;
        bump_revision(&tx)?;
    }
    tx.commit()?;
    Ok(next)
}
