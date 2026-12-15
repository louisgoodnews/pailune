//! Real import, apply, remove and clean slate jobs, run through the pool.

use crate::jobs::tests::wait_all;
use crate::mod_engine::tests::fixture;
use std::fs;

/// Imports, apply, remove and clean slate run through the real job tasks.
#[test]
fn real_jobs_import_apply_remove_and_reset() {
    use crate::config::paths::DataPaths;
    use crate::db;
    use crate::jobs::pool::JobPool;
    use crate::jobs::{JobKind, tasks};
    use crate::mod_engine::registry;
    use std::sync::Arc;

    let fx = fixture();
    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    let pool = JobPool::spawn(3, paths.clone(), Arc::new(tasks::run), Arc::new(|| {}));
    let import = |name: &str| JobKind::Import {
        source: fx.sources.join(name),
        replace: None,
    };
    let ids = [
        pool.submit(import("Cool Mod"), &fx.config),
        pool.submit(import("Overlay"), &fx.config),
    ];
    let results = wait_all(&pool, &ids);
    assert!(results.iter().all(Result::is_ok), "{results:?}");

    let mut conn = db::open(&paths.database).unwrap();
    assert_eq!(
        db::mods::load(&conn).unwrap().mods.len(),
        2,
        "parallel imports both registered"
    );
    db::mods::update(&mut conn, |r| Ok(registry::with_all(r, true))).unwrap();
    let apply = pool.submit(JobKind::Apply, &fx.config);
    let analyze = pool.submit(JobKind::AnalyzeConflicts(1), &fx.config);
    assert!(wait_all(&pool, &[apply, analyze]).iter().all(Result::is_ok));
    assert_eq!(db::links::load(&conn).unwrap().links.len(), 3);
    assert!(
        paths.mod_logs.join("Cool Mod.log").is_file(),
        "per-mod log written"
    );

    let remove = pool.submit(JobKind::Remove("Cool Mod".into()), &fx.config);
    assert!(wait_all(&pool, &[remove])[0].is_ok());
    assert!(
        !fx.config.game.dir.join("bin64/CoolMod.asi").exists(),
        "redeployed without the mod"
    );
    assert_eq!(db::links::load(&conn).unwrap().links.len(), 2);

    let reset = pool.submit(JobKind::CleanSlate, &fx.config);
    assert!(wait_all(&pool, &[reset])[0].is_ok());
    assert!(db::links::load(&conn).unwrap().links.is_empty());
    assert_eq!(
        fs::read_to_string(fx.config.game.dir.join("meta/0.papgt")).unwrap(),
        "vanilla-papgt"
    );
    assert!(
        db::mods::load(&conn)
            .unwrap()
            .mods
            .iter()
            .all(|m| !m.enabled)
    );
    assert!(!db::events::recent(&conn, 50, None).unwrap().is_empty());
}
