//! Undeploy must not remove files that something else wrote over a link.

use crate::mod_engine::tests::{enabled_registry, fixture};
use crate::mod_engine::{install, plan};
use crate::symlink::journal::NullJournal;
use crate::symlink::{Manifest, deploy, undeploy};
use std::fs;

/// Undeploy keeps a replacement that the game or Steam wrote over a link.
#[test]
fn undeploy_leaves_foreign_replacements_alone() {
    let fx = fixture();
    install::import(&fx.sources.join("Overlay"), &fx.staging).unwrap();
    let reg = enabled_registry(&fx);
    let link_plan = plan::build(&fx.config, &fx.staging, &reg).unwrap();
    let mut manifest = Manifest::default();
    deploy::deploy(
        &link_plan,
        &[fx.staging.as_path()],
        &mut manifest,
        &mut NullJournal,
    )
    .unwrap();
    let papgt = fx.config.game.dir.join("bin64/winmm.dll");
    fs::remove_file(&papgt).unwrap();
    fs::write(&papgt, "steam-update").unwrap();
    let report = undeploy::undeploy(&mut manifest, &mut NullJournal).unwrap();
    assert_eq!(report.warnings.len(), 1);
    assert_eq!(fs::read_to_string(&papgt).unwrap(), "steam-update");
}
