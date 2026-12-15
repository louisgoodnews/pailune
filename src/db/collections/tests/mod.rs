use super::*;

#[test]
fn stores_collections_and_links_members() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = crate::db::open(&dir.path().join("c.sqlite3")).unwrap();
    let member = |position, mod_id, file_id| Member {
        position,
        mod_id,
        file_id,
        optional: false,
        selected: true,
        title: "t".into(),
        size: 1,
        mod_name: None,
    };
    let c = Collection {
        slug: "abc".into(),
        name: "QOL".into(),
        revision: 3,
        members: vec![member(0, 1, 10), member(1, 2, 20)],
    };
    save(&mut conn, &c).unwrap();
    link_member(&conn, "abc", 2, 20, "Two").unwrap();
    let loaded = load(&conn).unwrap();
    assert_eq!(loaded[0].members[1].mod_name.as_deref(), Some("Two"));
    assert_eq!((loaded[0].revision, loaded[0].members.len()), (3, 2));
    delete(&conn, "abc").unwrap();
    assert!(load(&conn).unwrap().is_empty());
}
