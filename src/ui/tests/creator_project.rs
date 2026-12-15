//! Save and Open of Visual Creator projects, driven through the app without a file dialog.

use super::app;
use crate::mod_engine::tests::fixture;
use crate::ui::{Action, CreatorAction};
use crate::visual::project::project_folder_name;

/// A saved graph reopens equal to the original in a new app, as after a restart.
#[test]
fn save_then_open_after_restart_restores_the_same_graph() {
    let fx = fixture();
    let mut before_restart = app(&fx);
    before_restart.dispatch(Action::Creator(CreatorAction::LoadTemplate(
        "crate_coins".into(),
    )));
    let original = before_restart.creator.graph.clone();
    before_restart.dispatch(Action::Creator(CreatorAction::SaveProject));
    assert!(!before_restart.creator.has_unsaved_changes());
    drop(before_restart);

    let mut after_restart = app(&fx);
    assert_ne!(after_restart.creator.graph, original);
    let dir = after_restart
        .paths
        .projects
        .join(project_folder_name(&original.title));
    after_restart.dispatch(Action::Creator(CreatorAction::LoadProject(dir)));

    assert_eq!(after_restart.creator.graph, original);
    assert!(!after_restart.creator.has_unsaved_changes());
}

/// A graph that was never saved, or changed since its last save, counts as unsaved.
#[test]
fn edits_after_a_save_count_as_unsaved_changes() {
    let fx = fixture();
    let mut app = app(&fx);
    assert!(app.creator.has_unsaved_changes());

    app.dispatch(Action::Creator(CreatorAction::SaveProject));
    assert!(!app.creator.has_unsaved_changes());

    app.dispatch(Action::Creator(CreatorAction::ClearGraph));
    assert!(app.creator.has_unsaved_changes());
}

/// Opening a folder inside the staging folder fails and leaves the graph as it was.
#[test]
fn opening_a_folder_inside_staging_keeps_the_current_graph() {
    let fx = fixture();
    let mut app = app(&fx);
    let before = app.creator.graph.clone();
    let inside = app.paths.staging.join("Some Mod");
    std::fs::create_dir_all(&inside).unwrap();

    let result = app.creator_action(CreatorAction::LoadProject(inside));

    assert!(result.is_err());
    assert_eq!(app.creator.graph, before);
}
