//! Tests for saving a compiled graph to the staging folder.

use crate::visual::compiler::compile;
use crate::visual::templates;
use tempfile::tempdir;

/// Saving to staging creates valid mod files.
#[test]
fn save_to_staging_creates_valid_mod_files() {
    let template = templates::crate_coin_rewards(100);
    let compiled = compile(&template).expect("compiles");

    let tmp = tempdir().expect("tempdir");
    let mod_dir = compiled
        .save_to_staging(tmp.path())
        .expect("saved to staging");

    assert!(mod_dir.join("modinfo.json").is_file());
    assert!(mod_dir.join("graph.json").is_file());
    assert!(mod_dir.join("README.md").is_file());
    assert!(mod_dir.join("crate_coin_rewards.field.json").is_file());

    let modinfo_content = std::fs::read_to_string(mod_dir.join("modinfo.json")).unwrap();
    let modinfo: serde_json::Value = serde_json::from_str(&modinfo_content).unwrap();
    assert_eq!(modinfo["name"], "Crate Coin Rewards");
    assert_eq!(modinfo["type"], "json");
}
