//! Per-page UI state. Plain data; behaviour lives in [`super::actions`].

mod creator;
mod data;
mod mods;
mod nexus;
mod profiles;
mod saves;

pub use self::creator::CreatorState;
pub use self::data::{ActiveFieldEdit, DataBrowserState};
pub use self::mods::{CreateModDraft, ListImport, ModsState, SpawnProjectDraft};
pub use self::nexus::{Incoming, NexusState};
pub use self::profiles::ProfilesState;
pub use self::saves::{ListOp, SaveView};

use crate::jobs::{JobId, JobKind};
use crate::logging::Event;
use std::time::Instant;

/// Lifecycle of a job as shown in the jobs panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobState {
    Queued,
    Running,
    Succeeded,
    Failed,
}

/// One row of the jobs panel.
#[derive(Debug, Clone, PartialEq)]
pub struct JobView {
    pub id: JobId,
    pub kind: JobKind,
    pub title: String,
    pub state: JobState,
    pub progress: Option<(u64, Option<u64>)>,
    pub finished_at: Option<Instant>,
}

/// Requests only the window can carry out, collected while dispatching
/// and executed at the end of the frame.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowRequests {
    /// Close Pailune (through the normal close, so its guard applies).
    pub quit: bool,
    /// Text to put on the clipboard.
    pub clipboard: Option<String>,
}

/// Log page state.
#[derive(Debug, Clone, Default)]
pub struct LogState {
    pub events: Vec<Event>,
    /// Show only events of the selected mod.
    pub only_selected: bool,
}
