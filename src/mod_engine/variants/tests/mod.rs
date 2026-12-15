use super::*;

#[test]
fn detects_alternative_option_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    [
        "Human Female/0009/character/a.xml",
        "Dwarf Female/0009/character/a.xml",
        "docs/readme.txt",
        "0012/ui/x.css",
    ]
    .iter()
    .for_each(|p| {
        fs::create_dir_all(root.join(p).parent().unwrap()).unwrap();
        fs::write(root.join(p), "x").unwrap();
    });
    let found = variants(root);
    assert_eq!(found, ["Dwarf Female", "Human Female"]);
    assert_eq!(
        effective(&found, Some("Human Female")).map(String::as_str),
        Some("Human Female")
    );
    assert_eq!(
        effective(&found, Some("gone")).map(String::as_str),
        Some("Dwarf Female")
    );
    assert!(
        variants(&root.join("Human Female")).is_empty(),
        "a single layout is no variant set"
    );
}

#[test]
fn a_single_layout_folder_is_a_wrapper() {
    use crate::mod_engine::plan::{Placement, deployable_files};
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    [
        "Plugin.asi",
        "Mod Enhanced/0009/character/a.pac",
        "readme.txt",
    ]
    .iter()
    .for_each(|p| {
        fs::create_dir_all(root.join(p).parent().unwrap()).unwrap();
        fs::write(root.join(p), "x").unwrap();
    });
    assert!(variants(root).is_empty(), "no choice to make");
    let files: Vec<(String, Placement)> = deployable_files(root, None)
        .unwrap()
        .into_iter()
        .map(|f| (f.rel.to_string_lossy().replace('\\', "/"), f.place))
        .collect();
    assert_eq!(
        files,
        [
            ("0009/character/a.pac".to_string(), Placement::Pack),
            ("Plugin.asi".to_string(), Placement::Bin64)
        ]
    );
}
