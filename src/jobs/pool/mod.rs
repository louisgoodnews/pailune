//! A fixed-size worker pool plus one dedicated lane for game-directory jobs.
//!
//! Exclusive jobs get their own single thread and queue, so they run in the
//! order they were submitted (FIFO) and never occupy the shared workers that
//! run downloads, imports and analyses.

mod state;
mod worker;

pub use state::JobPool;
use state::Queued;
pub use state::Runner;
use state::Shared;
use worker::work;
