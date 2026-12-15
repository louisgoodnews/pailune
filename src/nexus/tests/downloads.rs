//! Download, install and update check through the mock API.

use super::mock::{mock_api, mod_archive};
use crate::config::paths::DataPaths;
use crate::db;
use crate::jobs::pool::JobPool;
use crate::jobs::tests::wait_all;
use crate::jobs::{JobKind, JobOutput, tasks};
use crate::mod_engine::tests::fixture;
use crate::nexus::download::DownloadJob;
use std::sync::Arc;

/// A download installs through the API, updates are found, and a bad key is reported.
#[test]
fn downloads_installs_and_finds_updates_through_the_api() {
    let _serial = crate::nexus::limits::tests::TEST_LOCK
        .lock()
        .unwrap_or_else(|p| p.into_inner());
    let fx = fixture();
    let mut config = fx.config.clone();
    let (api, cdn_hits) = mock_api(mod_archive());
    config.nexus.api_url = Some(api);
    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    crate::nexus::key::save(&paths.nexus_key, "secret").unwrap();
    let pool = JobPool::spawn(2, paths.clone(), Arc::new(tasks::run), Arc::new(|| {}));

    let job = DownloadJob {
        mod_id: 5,
        file_id: 50,
        nxm: None,
        replace: None,
        collection: None,
    };
    let download = pool.submit(JobKind::Download(job), &config);
    let result = wait_all(&pool, &[download]).remove(0);
    assert!(result.is_ok(), "{result:?}");
    assert!(
        fx.staging.join("Test Mod/plugin.asi").is_file(),
        "wrapper folder hoisted"
    );
    let conn = db::open(&paths.database).unwrap();
    let entry = db::mods::load(&conn)
        .unwrap()
        .mods
        .into_iter()
        .find(|m| m.name == "Test Mod")
        .unwrap();
    assert!(entry.source.contains("MD5 verified"), "{}", entry.source);
    assert_eq!(
        cdn_hits.load(std::sync::atomic::Ordering::SeqCst),
        2,
        "interrupted once, then resumed"
    );
    let origin = entry.nexus.expect("nexus origin recorded");
    assert_eq!((origin.mod_id, origin.file_id), (5, 50));
    assert_eq!(
        crate::nexus::limits::current().hourly,
        Some(77),
        "rate limit headers recorded"
    );

    let check = pool.submit(JobKind::CheckUpdates, &config);
    match wait_all(&pool, &[check]).remove(0) {
        Ok(JobOutput::Updates { outdated, failed }) => {
            assert_eq!(
                (outdated, failed),
                (
                    vec![("Test Mod".to_string(), "test-1.1.zip".to_string())],
                    0
                )
            );
        }
        other => panic!("{other:?}"),
    }

    // Without the key the API refuses, and the error says why.
    crate::nexus::key::save(&paths.nexus_key, "wrong").unwrap();
    let denied = pool.submit(JobKind::ValidateKey, &config);
    let err = wait_all(&pool, &[denied]).remove(0).unwrap_err();
    assert!(err.contains("rejected the API key"), "{err}");
}
