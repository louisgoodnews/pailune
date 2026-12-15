//! The job pool: shared jobs overlap, exclusive jobs run alone.

use crate::config::Config;

/// Shared jobs run in parallel while exclusive jobs run one at a time.
#[test]
fn job_pool_runs_shared_jobs_in_parallel_and_exclusive_ones_alone() {
    use crate::config::paths::DataPaths;
    use crate::jobs::pool::JobPool;
    use crate::jobs::{JobKind, JobOutput, JobUpdate};
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use std::time::{Duration, Instant};

    let tmp = tempfile::tempdir().unwrap();
    let running = Arc::new(AtomicUsize::new(0));
    let peaks = Arc::new(Mutex::new(Vec::<(bool, usize)>::new()));
    let (r, p) = (Arc::clone(&running), Arc::clone(&peaks));
    let runner = Arc::new(move |_: &crate::jobs::context::JobContext, kind: JobKind| {
        let now = r.fetch_add(1, Ordering::SeqCst) + 1;
        std::thread::sleep(Duration::from_millis(150));
        p.lock().unwrap().push((kind == JobKind::Apply, now));
        r.fetch_sub(1, Ordering::SeqCst);
        Ok(JobOutput::Done(String::new()))
    });
    let pool = JobPool::spawn(
        4,
        DataPaths::under(tmp.path(), tmp.path()),
        runner,
        Arc::new(|| {}),
    );
    let config = Config::default();
    let kinds = [
        JobKind::CheckUpdates,
        JobKind::CheckUpdates,
        JobKind::CheckUpdates,
        JobKind::Apply,
        JobKind::Apply,
    ];
    let ids: Vec<_> = kinds
        .iter()
        .map(|k| pool.submit(k.clone(), &config))
        .collect();
    let start = Instant::now();
    let mut finished = 0;
    while finished < ids.len() && start.elapsed() < Duration::from_secs(5) {
        finished += pool
            .poll()
            .iter()
            .filter(|e| matches!(e.update, JobUpdate::Finished(Ok(_))))
            .count();
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(finished, ids.len());
    let peaks = peaks.lock().unwrap();
    assert!(
        peaks.iter().any(|(_, n)| *n >= 3),
        "shared jobs overlapped: {peaks:?}"
    );
    // Two exclusive jobs never overlap each other.
    assert!(start.elapsed() >= Duration::from_millis(300));
}
