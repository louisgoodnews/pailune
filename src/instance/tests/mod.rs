use super::*;

#[test]
fn second_instance_hands_off_and_spool_keeps_order() {
    let tmp = tempfile::tempdir().unwrap();
    let paths = DataPaths::under(tmp.path(), tmp.path());
    let primary = bootstrap(&paths, &["nxm://a/mods/1/files/1".into()]).unwrap();
    assert!(matches!(primary, Startup::RunGui(_)));
    let secondary = bootstrap(&paths, &["nxm://a/mods/2/files/2".into()]).unwrap();
    assert!(matches!(secondary, Startup::HandedOff));
    assert!(matches!(
        bootstrap(&paths, &[]).unwrap(),
        Startup::HandedOff
    ));
    assert_eq!(
        drain(&paths.spool),
        [
            "nxm://a/mods/1/files/1",
            "nxm://a/mods/2/files/2",
            FOCUS_REQUEST
        ]
    );
    assert!(drain(&paths.spool).is_empty());
    drop(primary);
    assert!(
        matches!(bootstrap(&paths, &[]).unwrap(), Startup::RunGui(_)),
        "lock released on drop"
    );
}
