//! Packaging a mod into a versioned distribution archive.

use super::app;
use crate::mod_engine::tests::fixture;
use crate::ui::Action;
use std::fs;

/// Packaging a mod writes a versioned distribution archive to the exports folder.
#[test]
fn package_mod_action_creates_distribution_archive() {
    let fx = fixture();
    let mut app = app(&fx);

    // 1. Create a staged JSON mod
    app.dispatch(Action::Mod(crate::ui::ModAction::CreateMod {
        name: "QuickLoot".into(),
        author: "Dev".into(),
        version: "1.0".into(),
        description: "Loot faster".into(),
    }));

    // 2. Trigger PackageModPrompt
    app.dispatch(Action::Mod(crate::ui::ModAction::PackageModPrompt(
        "QuickLoot".into(),
    )));
    let draft = app.mods.package_mod.as_ref().expect("package draft");
    assert_eq!(draft.name, "QuickLoot");
    assert_eq!(draft.author, "Dev");
    assert_eq!(draft.version, "1.1"); // Auto-bumped

    // 3. Trigger PackageMod
    let meta = draft.clone();
    app.dispatch(Action::Mod(crate::ui::ModAction::PackageMod(meta)));
    assert!(app.mods.package_mod.is_none());

    // 4. Verify distribution archive in exports/
    let zip_path = app.paths.exports.join("QuickLoot-v1.1.zip");
    assert!(zip_path.exists());
    assert!(fs::metadata(&zip_path).unwrap().len() > 0);
}
