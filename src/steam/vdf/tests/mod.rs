use super::*;

#[test]
fn parses_library_folders() {
    let text = r#"
        "libraryfolders"
        {
            // comment
            "0" { "path" "/home/u/.local/share/Steam" "apps" { "228980" "1" } }
            "1" { "path" "/mnt/games\\lib" "apps" { "3321460" "2" } }
        }"#;
    let root = parse(text);
    let folders = root.get("libraryfolders").unwrap();
    let paths: Vec<_> = folders
        .entries()
        .iter()
        .filter_map(|(_, f)| f.get("path")?.as_str())
        .collect();
    assert_eq!(paths, ["/home/u/.local/share/Steam", "/mnt/games\\lib"]);
    assert!(
        folders
            .get("1")
            .unwrap()
            .get("apps")
            .unwrap()
            .get("3321460")
            .is_some()
    );
}
