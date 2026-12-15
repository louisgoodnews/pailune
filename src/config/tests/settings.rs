//! Settings: invalid values are refused, valid ones are saved and previewed.

use crate::mod_engine::tests::fixture;
use crate::ui::tests::{app, settle};
use crate::ui::{Action, Confirm, ModAction};

/// Invalid settings are refused, valid ones are saved and previewed live.
#[test]
fn settings_are_validated_saved_and_previewed() {
    use crate::ui::{SettingsPage, Tab};
    let fx = fixture();
    let mut app = app(&fx);
    app.draft.config.jobs.max_parallel = 99;
    app.dispatch(Action::SaveSettings);
    assert!(app.status.text.contains("parallel"), "{:?}", app.status);
    app.draft = app.draft.reset(SettingsPage::Advanced);
    app.draft.config.ui.scale = 1.5;
    app.draft.config.mods.enable_new = true;
    assert!(app.draft.is_changed(&app.config));
    app.dispatch(Action::SaveSettings);
    assert!(!app.draft.is_changed(&app.config), "{:?}", app.status);
    let saved = crate::config::file::load_or_create(&app.paths.config_file).unwrap();
    assert_eq!((saved.ui.scale, saved.mods.enable_new), (1.5, true));
    // New mods now start enabled.
    app.dispatch(Action::Mod(ModAction::ImportPaths(vec![
        fx.sources.join("Overlay"),
    ])));
    settle(&mut app);
    assert!(app.registry.mods.iter().all(|m| m.enabled));
    // Without confirmation, a delete goes straight to the trash.
    app.dispatch(Action::Ask(Confirm::DeleteMod("Overlay".into())));
    settle(&mut app);
    assert!(app.confirm.is_none() && app.registry.mods.is_empty());
    assert_eq!(app.tab, Tab::Mods);
}
