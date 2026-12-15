//! Applying is refused once the game has been updated since the backup.

use crate::jobs::tests::wait_all;
use crate::mod_engine::tests::fixture;
use std::fs;

/// Applying is refused when the game was updated after the backup.
#[test]
fn apply_refuses_after_a_game_update() {
    use crate::backup::snapshot;
    use crate::config::paths::DataPaths;
    use crate::jobs::pool::JobPool;
    use crate::jobs::{JobKind, tasks};
    use std::sync::Arc;

    let fx = fixture();
    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    let info = crate::steam::locate::resolve(&fx.config);
    snapshot::ensure_meta_backup(&info).unwrap();
    fs::write(info.meta_dir.join("0.paver"), "v2").unwrap();
    let pool = JobPool::spawn(1, paths, Arc::new(tasks::run), Arc::new(|| {}));
    let apply = pool.submit(JobKind::Apply, &fx.config);
    let error = wait_all(&pool, &[apply]).remove(0).unwrap_err();
    assert!(error.contains("updated"), "{error}");
}
