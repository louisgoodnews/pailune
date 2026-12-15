//! The job identifiers, access modes, outputs, updates and events the pool reports.

use crate::mod_engine::conflicts::ConflictReport;
use crate::nexus::collection::Collection;
use crate::nexus::{FileSummary, NexusFile, NexusMod, NexusUser};

/// Identifies a submitted job.
pub type JobId = u64;

/// How a job synchronises with others.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Access {
    Shared,
    Exclusive,
}

/// Successful job results.
#[derive(Debug, Clone, PartialEq)]
pub enum JobOutput {
    /// Generic completion message.
    Done(String),
    User(NexusUser),
    Mod(NexusMod, Vec<NexusFile>),
    /// `(mod name, newer file)` for every outdated mod, plus failed checks.
    Updates {
        outdated: Vec<(String, String)>,
        failed: usize,
    },
    Described(FileSummary),
    Collection(Collection),
    Conflicts(u64, ConflictReport),
}

/// Lifecycle notifications sent to the UI.
#[derive(Debug, Clone, PartialEq)]
pub enum JobUpdate {
    Started,
    /// Bytes or items done, with an optional total.
    Progress {
        done: u64,
        total: Option<u64>,
    },
    Finished(Result<JobOutput, String>),
}

/// One notification about one job.
#[derive(Debug, Clone, PartialEq)]
pub struct JobEvent {
    pub id: JobId,
    pub update: JobUpdate,
}
