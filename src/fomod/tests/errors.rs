//! Tests for the installer failures: broken XML and a broken installer.

use crate::fomod::parse::parse;

use super::write_mod;
use std::fs;

/// Broken XML is rejected, and the files sort ascending by default.
#[test]
fn rejects_broken_xml_and_sorts_ascending_by_default() {
    assert!(parse("<config><moduleName>x</config>").is_err());
    let config = parse(
        r#"<config><installSteps><installStep name="B"/><installStep name="a"/></installSteps></config>"#,
    )
    .unwrap();
    let names: Vec<_> = config.steps.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["a", "B"]);
}

/// A broken installer deploys nothing, and the error says why.
#[test]
fn a_broken_installer_deploys_nothing_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    write_mod(dir.path());
    fs::write(dir.path().join("FOMOD/ModuleConfig.xml"), "<config><oops").unwrap();
    let files = crate::mod_engine::plan::deployable_files(dir.path(), None).unwrap();
    assert!(files.is_empty(), "{files:?}");
    let details = crate::mod_engine::info::details(dir.path(), None).unwrap();
    assert!(details.installer_error.is_some() && details.variants.is_empty());
}
