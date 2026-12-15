use crate::logging::{Event, EventKind, Severity};

#[test]
fn trims_to_the_newest_events() {
    let dir = tempfile::tempdir().unwrap();
    let conn = crate::db::open(&dir.path().join("e.sqlite3")).unwrap();
    (0..10).for_each(|i| {
        super::insert(
            &conn,
            &Event::new(Severity::Info, EventKind::Job, None, format!("e{i}")),
        )
        .unwrap()
    });
    assert_eq!(super::trim(&conn, 3).unwrap(), 7);
    let left: Vec<_> = super::recent(&conn, 10, None)
        .unwrap()
        .into_iter()
        .map(|e| e.message)
        .collect();
    assert_eq!(left, ["e9", "e8", "e7"]);
    assert_eq!(super::trim(&conn, 3).unwrap(), 0);
}
