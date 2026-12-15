//! Background jobs executed in parallel on a worker pool.
//!
//! Jobs that touch the game directory or remove staged mods are
//! [`Access::Exclusive`]: they run one at a time. Everything else (imports,
//! downloads, Nexus queries, conflict analysis) runs concurrently.

pub mod context;
mod events;
mod kind;
pub mod pool;
pub mod tasks;

pub use events::Access;
pub use events::JobEvent;
pub use events::JobId;
pub use events::JobOutput;
pub use events::JobUpdate;
pub use kind::JobKind;

#[cfg(test)]
pub(crate) mod tests;
