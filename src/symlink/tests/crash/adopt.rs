//! A link left behind by an earlier run is adopted and undeployed cleanly.

use crate::mod_engine::tests::{enabled_registry, fixture, write};
use crate::mod_engine::{install, plan};
use crate::symlink::{Manifest, deploy, undeploy};
use std::fs;

/// A link left by an earlier run is adopted and undeployed like any other.
#[test]
fn orphan_links_from_older_runs_are_adopted() {
    let fx = fixture();
    install::import(&fx.sources.join("Overlay"), &fx.staging).unwrap();
    let papgt = fx.config.game.dir.join("bin64/winmm.dll");
    // An untracked earlier deploy: original in .bak, our link in place.
    fs::rename(&papgt, papgt.with_file_name("winmm.dll.bak")).unwrap();
    crate::platform::link_file(&fx.staging.join("Overlay/bin64/winmm.dll"), &papgt).unwrap();
    write(&fx.sources.join("unused"), "");
    let link_plan = plan::build(&fx.config, &fx.staging, &enabled_registry(&fx)).unwrap();
    let mut manifest = Manifest::default();
    let mut journal = crate::symlink::journal::NullJournal;
    let report = deploy::deploy(
        &link_plan,
        &[fx.staging.as_path()],
        &mut manifest,
        &mut journal,
    )
    .unwrap();
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    undeploy::undeploy(&mut manifest, &mut journal).unwrap();
    assert_eq!(fs::read_to_string(&papgt).unwrap(), "loader");
}
