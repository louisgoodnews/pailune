use super::*;

#[test]
fn finds_the_game_in_a_secondary_library() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Steam");
    let lib = tmp.path().join("games");
    fs::create_dir_all(root.join("steamapps")).unwrap();
    fs::create_dir_all(lib.join("steamapps/common/Crimson Desert")).unwrap();
    let folders = format!(
        "\"libraryfolders\" {{ \"0\" {{ \"path\" \"{}\" }} \"1\" {{ \"path\" \"{}\" }} }}",
        root.display(),
        lib.display()
    );
    fs::write(root.join("steamapps/libraryfolders.vdf"), folders).unwrap();
    fs::write(
        lib.join("steamapps/appmanifest_3321460.acf"),
        "\"AppState\" { \"appid\" \"3321460\" \"installdir\" \"Crimson Desert\" }",
    )
    .unwrap();
    let found = libraries(&root)
        .iter()
        .find_map(|l| installed_in(l, 3_321_460));
    assert_eq!(found, Some(lib.join("steamapps/common/Crimson Desert")));
    assert_eq!(
        libraries(&root).iter().find_map(|l| installed_in(l, 1)),
        None
    );
}

mod machine;
