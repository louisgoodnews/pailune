//! Reset refuses to restore while the metadata backup is out of date.

use crate::backup::{MetaBackup, reset, snapshot};
use crate::mod_engine::tests::fixture;
use crate::steam::locate;
use crate::symlink::Manifest;
use crate::symlink::journal::NullJournal;
use std::fs;

/// A restore is refused while the metadata backup is older than the game.
#[test]
fn outdated_meta_backup_blocks_restore() {
    let fx = fixture();
    let info = locate::resolve(&fx.config);
    snapshot::ensure_meta_backup(&info).unwrap();
    fs::write(info.meta_dir.join("0.paver"), "v2").unwrap();
    assert_eq!(snapshot::meta_backup_state(&info), MetaBackup::Outdated);
    assert!(reset::clean_slate(&info, &mut Manifest::default(), &mut NullJournal).is_err());
}
