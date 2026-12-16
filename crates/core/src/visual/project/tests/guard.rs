//! Tests that saving a project never touches the staging folder.

use crate::visual::project::{PROJECT_GRAPH_FILE, load_project, save_project};
use crate::visual::templates;
use tempfile::tempdir;

/// A staged mod's `graph.json` is left untouched when a project is saved beside it.
#[test]
fn saving_a_project_never_overwrites_a_staged_mod() {
    let tmp = tempdir().expect("tempdir");
    let staging = tmp.path().join("staging");
    let staged_graph = staging.join("Crate Coin Rewards").join("graph.json");
    std::fs::create_dir_all(staged_graph.parent().unwrap()).unwrap();
    std::fs::write(&staged_graph, "staged").unwrap();

    let project_dir = tmp.path().join("projects").join("Crate Coin Rewards");
    save_project(&project_dir, &staging, &templates::crate_coin_rewards(100)).expect("saved");

    assert_eq!(std::fs::read_to_string(&staged_graph).unwrap(), "staged");
    assert!(load_project(&project_dir, &staging).is_ok());
}

/// A project folder inside the staging folder is refused and writes nothing.
#[test]
fn project_inside_staging_is_refused() {
    let tmp = tempdir().expect("tempdir");
    let staging = tmp.path().join("staging");
    std::fs::create_dir_all(&staging).unwrap();
    let project_dir = staging.join("Mega Stacks");

    let result = save_project(&project_dir, &staging, &templates::mega_stacks(999));

    assert!(result.is_err());
    assert!(!project_dir.exists());
}

/// Opening a folder inside the staging folder is refused, even when it holds a valid graph.
#[test]
fn opening_a_project_inside_staging_is_refused() {
    let tmp = tempdir().expect("tempdir");
    let staging = tmp.path().join("staging");
    let inside = staging.join("Mega Stacks");
    std::fs::create_dir_all(&inside).unwrap();
    let text = serde_json::to_string(&templates::mega_stacks(999)).unwrap();
    std::fs::write(inside.join(PROJECT_GRAPH_FILE), text).unwrap();

    assert!(load_project(&inside, &staging).is_err());
}
