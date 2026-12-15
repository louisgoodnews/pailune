//! Test helpers and tests for the `jobs` module.

//! Job pool and Nexus connectivity: the pool runs jobs, and job tests share a
//! helper that waits for their results.

/// Waits until every listed job finished, returning their results in order.
pub(crate) fn wait_all(
    pool: &crate::jobs::pool::JobPool,
    ids: &[u64],
) -> Vec<Result<crate::jobs::JobOutput, String>> {
    use crate::jobs::JobUpdate;
    use std::collections::BTreeMap;
    use std::time::{Duration, Instant};
    let start = Instant::now();
    let mut done = BTreeMap::new();
    while done.len() < ids.len() && start.elapsed() < Duration::from_secs(20) {
        done.extend(pool.poll().into_iter().filter_map(|e| match e.update {
            JobUpdate::Finished(result) => Some((e.id, result)),
            _ => None,
        }));
        std::thread::sleep(Duration::from_millis(10));
    }
    ids.iter()
        .map(|id| done.remove(id).expect("job finished"))
        .collect()
}

mod apply;
mod imports;
mod nexus;
mod pending;
mod pool;
