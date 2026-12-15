//! The full cycle: import, deploy, clean slate and restore leave the game
//! files as they were.

use crate::backup::{MetaBackup, reset, snapshot};
use crate::mod_engine::model::ModKind;
use crate::mod_engine::tests::{enabled_registry, fixture};
use crate::mod_engine::{install, plan};
use crate::steam::locate;
use crate::symlink::journal::NullJournal;
use crate::symlink::{Manifest, PathState, deploy, path_state};
use std::fs;

/// Import, deploy and clean slate leave the game files as they were.
#[test]
fn full_cycle_is_non_destructive() {
    let fx = fixture();
    let info = locate::resolve(&fx.config);
    let game = &fx.config.game.dir;
    assert_eq!(snapshot::ensure_meta_backup(&info).unwrap(), 2);
    assert_eq!(snapshot::meta_backup_state(&info), MetaBackup::Current);

    let a = install::import(&fx.sources.join("Cool Mod"), &fx.staging).unwrap();
    let b = install::import(&fx.sources.join("Overlay"), &fx.staging).unwrap();
    assert!(
        fx.staging.join(&a).join("CoolMod.asi").is_file(),
        "wrapper hoisted"
    );
    assert!(install::import(&fx.sources.join("Overlay"), &fx.staging).is_err());

    let reg = enabled_registry(&fx);
    let kinds: Vec<ModKind> = reg.mods.iter().map(|m| m.kind).collect();
    assert_eq!(kinds, vec![ModKind::Asi, ModKind::Asi]);
    assert_eq!(b, "Overlay");

    let link_plan = plan::build(&fx.config, &fx.staging, &reg).unwrap();
    let mut manifest = Manifest::default();
    let report = deploy::deploy(
        &link_plan,
        &[fx.staging.as_path()],
        &mut manifest,
        &mut NullJournal,
    )
    .unwrap();
    assert_eq!(
        report.linked, 3,
        "the JSON patch needs PAZ support and is not linked"
    );
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert!(matches!(
        path_state(&game.join("bin64/CoolMod.asi")),
        PathState::Symlink(_)
    ));
    assert_eq!(
        fs::read_to_string(game.join("bin64/winmm.dll")).unwrap(),
        "modded-loader"
    );
    assert_eq!(
        fs::read_to_string(game.join("bin64/winmm.dll.bak")).unwrap(),
        "loader"
    );
    assert!(!game.join("bin64/readme.txt").exists());

    // Clean slate: links gone, originals back, foreign overlay archived.
    let report = reset::clean_slate(&info, &mut manifest, &mut NullJournal).unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_eq!(
        fs::read_to_string(game.join("bin64/winmm.dll")).unwrap(),
        "loader"
    );
    assert!(!game.join("bin64/CoolMod.asi").exists());
    assert!(!game.join("bin64/plugins").exists(), "created dirs removed");
    assert!(!game.join("bin64/mods").exists());
    assert!(game.join("0036.bak/0.paz").is_file());
    assert_eq!(snapshot::meta_backup_state(&info), MetaBackup::Current);
    assert_eq!(
        fs::read_to_string(game.join("0000/0.paz")).unwrap(),
        "vanilla-archive"
    );
    assert!(
        fx.staging.join("Overlay/bin64/winmm.dll").is_file(),
        "staging untouched"
    );
    assert_eq!(
        fs::read_to_string(fx.staging.join("Overlay/bin64/winmm.dll")).unwrap(),
        "modded-loader"
    );

    assert_eq!(reset::restore_overlays(&info).unwrap(), 1);
    assert!(game.join("0036/0.paz").is_file());
}
