//! Unit tests for the `package` module.

use std::fs;

use super::*;

/// Test bump version string.
#[test]
fn test_bump_version_string() {
    assert_eq!(bump_version_string("1.0"), "1.1");
    assert_eq!(bump_version_string("1.0.4"), "1.0.5");
    assert_eq!(bump_version_string("2"), "3");
    assert_eq!(bump_version_string(""), "1.0");
    assert_eq!(bump_version_string("beta"), "beta.1");
}

/// Test package mod creates zip with metadata and readme.
#[test]
fn test_package_mod_creates_zip_with_metadata_and_readme() {
    let temp = tempfile::tempdir().unwrap();
    let staging = temp.path().join("staging");
    let exports = temp.path().join("exports");
    let mod_dir = staging.join("MyCarryMod");
    fs::create_dir_all(&mod_dir).unwrap();

    let json_path = mod_dir.join("MyCarryMod.field.json");
    fs::write(
        &json_path,
        r#"{"format":3,"modinfo":{"title":"MyCarryMod","version":"1.0"},"targets":[]}"#,
    )
    .unwrap();

    let meta = PackageMetadata {
        name: "MyCarryMod".into(),
        author: "Tester".into(),
        version: "1.1".into(),
        description: "Increased carry weight".into(),
        bump_version: true,
    };

    let res = package_mod(&staging, "MyCarryMod", &exports, &meta).unwrap();
    assert!(res.archive_path.exists());
    assert_eq!(res.file_count, 3); // field.json, modinfo.json, README.md
    assert!(res.total_bytes > 0);

    // Verify zip contains the expected files
    let file = fs::File::open(&res.archive_path).unwrap();
    let mut archive = zip::ZipArchive::new(file).unwrap();
    let names: Vec<String> = (0..archive.len())
        .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
        .collect();

    assert!(names.contains(&"modinfo.json".to_string()));
    assert!(names.contains(&"README.md".to_string()));
    assert!(names.contains(&"MyCarryMod.field.json".to_string()));
}
