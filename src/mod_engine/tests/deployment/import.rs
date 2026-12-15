//! Importing under a name: replacing a mod only when asked, and sanitising names.

use crate::mod_engine::install;
use crate::mod_engine::tests::{fixture, write};

/// Importing under a name replaces an existing mod only when asked to.
#[test]
fn import_as_replaces_only_when_asked() {
    let fx = fixture();
    let v1 = fx.sources.join("v1.asi");
    let v2 = fx.sources.join("v2.asi");
    write(&v1, "one");
    write(&v2, "two");
    install::import_as(&v1, &fx.staging, "Camera", false).unwrap();
    assert!(install::import_as(&v2, &fx.staging, "Camera", false).is_err());
    install::import_as(&v2, &fx.staging, "Camera", true).unwrap();
    assert!(fx.staging.join("Camera/v2.asi").is_file());
    assert!(!fx.staging.join("Camera/v1.asi").exists());
    let archive = fx.sources.join("mod.7z");
    write(&archive, "7z");
    assert!(install::import(&archive, &fx.staging).is_err());
    assert!(
        !fx.staging.join("mod").exists(),
        "failed import leaves nothing behind"
    );
    assert_eq!(install::sanitize_name("../A: B?"), "_A_ B_");
}
