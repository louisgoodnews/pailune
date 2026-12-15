//! The job pool's state: the runner type, the queue entries and the pool itself.

use super::super::context::JobContext;
use super::super::{Access, JobEvent, JobId, JobKind, JobOutput};
use super::work;
use crate::config::Config;
use crate::config::paths::DataPaths;
use crate::error::Result;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex};
use std::thread;

/// Executes a job; injectable for tests.
pub type Runner = Arc<dyn Fn(&JobContext, JobKind) -> Result<JobOutput> + Send + Sync>;

/// A submitted job waiting for a worker.
pub(super) struct Queued {
    pub(super) id: JobId,
    pub(super) kind: JobKind,
    pub(super) config: Config,
}

/// Handle owned by the UI.
pub struct JobPool {
    pub(super) queue: Sender<Queued>,
    pub(super) exclusive: Sender<Queued>,
    pub(super) events: Receiver<JobEvent>,
    pub(super) next_id: AtomicU64,
}

/// State shared by all worker threads.
pub(super) struct Shared {
    pub(super) queue: Mutex<Receiver<Queued>>,
    pub(super) events: Sender<JobEvent>,
    pub(super) paths: DataPaths,
    pub(super) runner: Runner,
    pub(super) notify: Arc<dyn Fn() + Send + Sync>,
    pub(super) game_lock: Arc<Mutex<()>>,
}

impl JobPool {
    /// Starts `workers` threads; `notify` is called after every event.
    pub fn spawn(
        workers: usize,
        paths: DataPaths,
        runner: Runner,
        notify: Arc<dyn Fn() + Send + Sync>,
    ) -> Self {
        let (queue_tx, queue_rx) = channel();
        let (exclusive_tx, exclusive_rx) = channel();
        let (events_tx, events_rx) = channel();
        let shared = Arc::new(Shared {
            queue: Mutex::new(queue_rx),
            events: events_tx,
            paths,
            runner,
            notify,
            game_lock: Arc::new(Mutex::new(())),
        });
        (0..workers.max(1)).for_each(|n| {
            let shared = Arc::clone(&shared);
            let _ = thread::Builder::new()
                .name(format!("pailune-job-{n}"))
                .spawn(move || work(&shared, &shared.queue));
        });
        let lane = Arc::clone(&shared);
        let exclusive_rx = Mutex::new(exclusive_rx);
        let _ = thread::Builder::new()
            .name("pailune-game".into())
            .spawn(move || work(&lane, &exclusive_rx));
        Self {
            queue: queue_tx,
            exclusive: exclusive_tx,
            events: events_rx,
            next_id: AtomicU64::new(1),
        }
    }

    /// Queues a job with a snapshot of the configuration; returns its id.
    pub fn submit(&self, kind: JobKind, config: &Config) -> JobId {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let lane = match kind.access() {
            Access::Exclusive => &self.exclusive,
            Access::Shared => &self.queue,
        };
        let _ = lane.send(Queued {
            id,
            kind,
            config: config.clone(),
        });
        id
    }

    /// Drains every event that has arrived so far.
    pub fn poll(&self) -> Vec<JobEvent> {
        std::iter::from_fn(|| self.events.try_recv().ok()).collect()
    }
}
