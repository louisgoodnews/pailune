//! The worker loop that takes queued jobs and runs them one at a time.

use super::super::context::JobContext;
use super::super::{Access, JobUpdate};
use super::Queued;
use super::Shared;
use crate::logging::{Event, EventKind, Severity};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, Mutex};

/// Worker loop: take the next job from `queue` until the pool is dropped.
pub(super) fn work(shared: &Shared, queue: &Mutex<Receiver<Queued>>) {
    // The receiver lock is released as soon as one job has been taken.
    let next = || queue.lock().ok().and_then(|rx| rx.recv().ok());
    std::iter::from_fn(next).for_each(|job| run_one(shared, job));
}

/// Runs one job: reports start, executes it (under the game lock if
/// exclusive), journals failures and reports the result.
fn run_one(shared: &Shared, job: Queued) {
    let ctx = JobContext {
        id: job.id,
        paths: shared.paths.clone(),
        config: job.config,
        events: shared.events.clone(),
        notify: Arc::clone(&shared.notify),
        game_lock: Arc::clone(&shared.game_lock),
    };
    ctx.send(JobUpdate::Started);
    let title = job.kind.title();
    tracing::debug!(job = job.id, %title, "job started");
    let outcome = catch_unwind(AssertUnwindSafe(|| match job.kind.access() {
        Access::Exclusive => {
            let _guard = ctx.lock_game();
            (shared.runner)(&ctx, job.kind)
        }
        Access::Shared => (shared.runner)(&ctx, job.kind),
    }));
    let result = match outcome {
        Ok(Ok(output)) => Ok(output),
        Ok(Err(err)) => Err(err.to_string()),
        Err(_) => Err(format!("{title} crashed — see the log file")),
    };
    if let Err(err) = &result {
        // Failures are journaled so they show up in the Log tab as well.
        let event = Event::new(
            Severity::Error,
            EventKind::Job,
            None,
            format!("{title} failed: {err}"),
        );
        match ctx.db() {
            Ok(conn) => ctx.journal(&conn, event),
            Err(db_err) => tracing::error!(job = job.id, %title, %err, %db_err, "job failed"),
        }
    }
    ctx.send(JobUpdate::Finished(result));
}
