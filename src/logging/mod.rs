//! Diagnostics: a rolling application log plus a structured event journal.
//!
//! Every [`Event`] goes to three sinks: the `tracing` log file
//! (`logs/pailune.log.YYYY-MM-DD`), the `events` table in SQLite, and — when it
//! concerns a mod — that mod's own log (`logs/mods/<mod>.log`).

mod event;
pub mod init;
pub mod journal;
mod kind;
mod severity;

pub use event::Event;
pub use event::as_text;
pub use event::timestamp;
pub use kind::EventKind;
pub use severity::Severity;
