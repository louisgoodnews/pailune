//! Reads and bumps the mod list revision and the deployed revision.

use super::load;
use crate::error::Result;
use crate::mod_engine::model::Registry;
use rusqlite::Connection;

/// Key/value entry counting changes to the mod list.
pub(super) const REVISION_KEY: &str = "registry_revision";

/// Key/value entry holding the revision last deployed.
pub(super) const DEPLOYED_KEY: &str = "deployed_revision";

/// Reads a revision counter from the key/value table.
pub(super) fn revision(conn: &Connection, key: &str) -> Result<Option<i64>> {
    Ok(super::super::get_value(conn, key)?.and_then(|v| v.parse().ok()))
}

/// Marks the registry (or a staged mod's files) as changed.
pub fn bump_revision(conn: &Connection) -> Result<()> {
    let next = revision(conn, REVISION_KEY)?.unwrap_or(0) + 1;
    super::super::set_value(conn, REVISION_KEY, Some(&next.to_string()))
}

/// Loads the registry together with its revision, consistently.
pub fn load_with_revision(conn: &Connection) -> Result<(Registry, i64)> {
    let tx = conn.unchecked_transaction()?;
    let loaded = (load(&tx)?, revision(&tx, REVISION_KEY)?.unwrap_or(0));
    tx.commit()?;
    Ok(loaded)
}

/// Records which revision is deployed; `None` after unlinking everything.
pub fn set_deployed_revision(conn: &Connection, deployed: Option<i64>) -> Result<()> {
    super::super::set_value(
        conn,
        DEPLOYED_KEY,
        deployed.map(|r| r.to_string()).as_deref(),
    )
}
