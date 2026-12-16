//! Tests that a saved project reopens with the same graph.

use crate::visual::project::{load_project, save_project};
use crate::visual::templates;
use tempfile::tempdir;

/// A saved graph reopens equal to the original after the first copy is dropped.
#[test]
fn save_close_and_reopen_keeps_nodes_connections_and_parameters() {
    let tmp = tempdir().expect("tempdir");
    let project_dir = tmp.path().join("projects").join("crate_coins");
    let staging = tmp.path().join("staging");
    let original = templates::crate_coin_rewards(100);

    save_project(&project_dir, &staging, &original).expect("saved");
    let expected = original.clone();
    drop(original);

    let reopened = load_project(&project_dir, &staging).expect("reopened");
    assert!(!reopened.nodes.is_empty());
    assert!(!reopened.connections.is_empty());
    assert_eq!(reopened, expected);
}

/// Saving a second time replaces the first save with the newer graph.
#[test]
fn resaving_a_project_replaces_its_graph() {
    let tmp = tempdir().expect("tempdir");
    let project_dir = tmp.path().join("project");
    let staging = tmp.path().join("staging");

    save_project(&project_dir, &staging, &templates::crate_coin_rewards(100)).expect("first");
    let newer = templates::crate_coin_rewards(250);
    save_project(&project_dir, &staging, &newer).expect("second");

    assert_eq!(
        load_project(&project_dir, &staging).expect("reopened"),
        newer
    );
}
