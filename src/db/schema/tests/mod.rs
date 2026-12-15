use super::MIGRATIONS;

/// A database created by an older Pailune keeps its rows when upgraded.
#[test]
fn upgrades_a_version_1_database() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.sqlite3");
    {
        let conn = rusqlite::Connection::open(&path).unwrap();
        conn.execute_batch(MIGRATIONS[0]).unwrap();
        conn.execute_batch(
            "PRAGMA user_version = 1;
             INSERT INTO mods (name, position, enabled, kind, file_count, installed_at)
             VALUES ('Old', 0, 1, 'asi', 2, 7);",
        )
        .unwrap();
    }
    let conn = crate::db::open(&path).unwrap();
    let registry = crate::db::mods::load(&conn).unwrap();
    assert_eq!(registry.mods.len(), 1);
    assert_eq!(
        (registry.mods[0].file_count, registry.mods[0].paz_files),
        (2, 0)
    );
    let version: i64 = conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, MIGRATIONS.len() as i64);
}
