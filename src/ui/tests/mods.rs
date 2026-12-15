//! Mod list actions: importing, enabling, applying and deleting, moving in the
//! load order, and creating a new JSON mod.

use super::{app, settle};
use crate::mod_engine::tests::fixture;
use crate::ui::{Action, Confirm, DeployAction, ModAction};
use std::fs;

/// Imports two mods, applies them, deletes one and restores it from undo.
#[test]
fn import_enable_apply_and_delete() {
    let fx = fixture();
    let mut app = app(&fx);
    app.dispatch(Action::Mod(ModAction::ImportPaths(vec![
        fx.sources.join("Cool Mod"),
        fx.sources.join("Overlay"),
    ])));
    settle(&mut app);
    assert_eq!(app.registry.mods.len(), 2);
    assert!(!app.dirty, "nothing enabled yet");
    app.dispatch(Action::Mod(ModAction::SetAll(true)));
    assert!(app.dirty);
    app.dispatch(Action::Deploy(DeployAction::Apply));
    settle(&mut app);
    assert!(!app.dirty, "{:?}", app.status);
    assert_eq!(app.deployed_links, 3);
    app.dispatch(Action::Mod(ModAction::Select("Cool Mod".into())));
    assert!(
        app.mods
            .details
            .as_ref()
            .is_some_and(|(n, d)| n == "Cool Mod" && !d.readmes.is_empty())
    );
    app.config.behavior.confirm_deletes = true;
    app.dispatch(Action::Ask(Confirm::DeleteMod("Cool Mod".into())));
    assert!(app.confirm.is_some(), "asks when the user wants it");
    app.dispatch(Action::Mod(ModAction::Delete("Cool Mod".into())));
    settle(&mut app);
    assert_eq!(
        (
            app.registry.mods.len(),
            app.deployed_links,
            app.confirm.clone()
        ),
        (1, 2, None)
    );
    assert!(
        app.mods.selected.is_none(),
        "selection cleared with the mod"
    );
    // Deletes are recoverable: Undo brings the mod back with its files.
    let undo = app.mods.undo.clone().expect("undo offered");
    assert_eq!(app.mods.trash.len(), 1);
    app.dispatch(Action::Mod(ModAction::RestoreDeleted(undo)));
    settle(&mut app);
    assert!(
        app.registry.mods.iter().any(|m| m.name == "Cool Mod"),
        "{:?}",
        app.status
    );
    assert!(fx.staging.join("Cool Mod/CoolMod.asi").is_file());
    assert!(app.mods.trash.is_empty() && app.mods.undo.is_none());
}

/// Moving a mod to a load-order position reorders the registry.
#[test]
fn mods_move_to_a_load_order_number() {
    use crate::mod_engine::model::MoveTo;
    let fx = fixture();
    let mut app = app(&fx);
    app.dispatch(Action::Mod(ModAction::ImportPaths(vec![
        fx.sources.join("Cool Mod"),
        fx.sources.join("Overlay"),
    ])));
    settle(&mut app);
    let first = app.registry.mods[0].name.clone();
    app.dispatch(Action::Mod(ModAction::Move(
        first.clone(),
        MoveTo::Position(2),
    )));
    assert_eq!(app.registry.mods[1].name, first);
}

/// Creating a JSON mod writes its format 3 file and selects it.
#[test]
fn creates_new_json_mod_with_metadata_and_opens_it() {
    let fx = fixture();
    let mut app = app(&fx);

    // 1. Open prompt
    app.dispatch(Action::Mod(ModAction::CreateModPrompt));
    assert!(app.mods.create_mod.is_some());

    // 2. Submit new mod creation
    app.dispatch(Action::Mod(ModAction::CreateMod {
        name: "Carry Capacity 500".into(),
        author: "Khione".into(),
        version: "1.2".into(),
        description: "Increase max carry weight".into(),
    }));

    // 3. Prompt closes, mod is registered and selected
    assert!(app.mods.create_mod.is_none());
    assert_eq!(app.mods.selected.as_deref(), Some("Carry Capacity 500"));
    assert!(
        app.registry
            .mods
            .iter()
            .any(|m| m.name == "Carry Capacity 500")
    );

    // 4. Staged file is valid format 3 JSON patch
    let staged_file = fx
        .staging
        .join("Carry Capacity 500/Carry Capacity 500.field.json");
    assert!(staged_file.is_file());
    let text = fs::read_to_string(&staged_file).unwrap();
    let json = crate::patch::document::check(&text).expect("valid json mod");
    assert_eq!(json.title, "Carry Capacity 500");
}
