//! Tests for mod requirements read from `modinfo.json`.

use super::write;
use crate::mod_engine::conflicts::ConflictReport;
use crate::mod_engine::model::Registry;
use crate::mod_engine::plan::deployable_files;
use crate::mod_engine::registry::discovered;
use crate::mod_engine::requirements::{add_missing, declared, missing};
use std::fs;

/// A registry holding one entry per name.
fn registry_of(names: &[&str]) -> Registry {
    Registry {
        mods: names.iter().map(|n| discovered(n, 0)).collect(),
    }
}

#[test]
fn existing_modinfo_without_requirements_loads_unchanged() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Old Mod");
    let modinfo = r#"{"name": "Old Mod", "version": "1.0", "modinfo": {"title": "Old"}}"#;
    write(&root.join("modinfo.json"), modinfo);
    write(&root.join("bin64/plugins/extra.asi"), "plugin");

    assert!(declared(&root).is_empty());
    let files = deployable_files(&root, None).unwrap();
    assert!(!files.is_empty());
    assert_eq!(
        fs::read_to_string(root.join("modinfo.json")).unwrap(),
        modinfo
    );
}

#[test]
fn declared_reads_names_and_skips_blank_and_non_string_entries() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    write(
        &root.join("modinfo.json"),
        r#"{"requirements": [" ASI Loader ", 3, "", "Base Mod"]}"#,
    );

    assert_eq!(declared(root), vec!["ASI Loader", "Base Mod"]);
}

#[test]
fn invalid_modinfo_declares_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    write(&tmp.path().join("modinfo.json"), "{not json");

    assert!(declared(tmp.path()).is_empty());
}

#[test]
fn missing_matches_names_ignoring_case() {
    let registry = registry_of(&["ASI Loader"]);
    let wanted = vec!["asi loader".to_string(), "Base Mod".to_string()];

    assert_eq!(missing(&wanted, &registry), vec!["Base Mod"]);
}

#[test]
fn add_missing_flags_only_mods_with_absent_requirements() {
    let tmp = tempfile::tempdir().unwrap();
    let staging = tmp.path();
    write(
        &staging.join("Child/modinfo.json"),
        r#"{"requirements": ["Base Mod", "Present"]}"#,
    );
    write(&staging.join("Present/readme.txt"), "docs");
    let registry = registry_of(&["Child", "Present"]);

    let mut report = ConflictReport::new();
    add_missing(&mut report, staging, &registry);

    assert_eq!(report["Child"].missing, vec!["Base Mod"]);
    assert!(report["Child"].wins.is_empty() && report["Child"].loses.is_empty());
    assert!(!report.contains_key("Present"));
}

#[test]
fn missing_requirement_does_not_block_deployment() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path().join("Child");
    write(
        &root.join("modinfo.json"),
        r#"{"requirements": ["Absent"]}"#,
    );
    write(&root.join("bin64/plugins/extra.asi"), "plugin");

    let files = deployable_files(&root, None).unwrap();

    assert!(!files.is_empty());
}
