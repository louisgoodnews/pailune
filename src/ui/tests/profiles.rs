//! Profiles: saving the enabled set under a name and loading it again.

use super::{app, settle};
use crate::mod_engine::tests::fixture;
use crate::ui::{Action, Level, ModAction, ProfileAction};

/// Saving a profile and loading it again restores the enabled set; empty names are refused.
#[test]
fn profiles_save_and_load() {
    let fx = fixture();
    let mut app = app(&fx);
    app.dispatch(Action::Mod(ModAction::ImportPaths(vec![
        fx.sources.join("Cool Mod"),
        fx.sources.join("Overlay"),
    ])));
    settle(&mut app);
    app.dispatch(Action::Mod(ModAction::SetEnabled("Overlay".into(), true)));
    app.dispatch(Action::Profile(ProfileAction::Save("Loader only".into())));
    app.dispatch(Action::Mod(ModAction::SetAll(true)));
    app.dispatch(Action::Profile(ProfileAction::Load("Loader only".into())));
    let enabled: Vec<_> = app
        .registry
        .mods
        .iter()
        .filter(|m| m.enabled)
        .map(|m| m.name.as_str())
        .collect();
    assert_eq!(enabled, ["Overlay"]);
    assert_eq!(app.profiles.book.active.as_deref(), Some("Loader only"));
    app.dispatch(Action::Profile(ProfileAction::Save("  ".into())));
    assert_eq!(app.status.level, Level::Error, "empty names are refused");
}
