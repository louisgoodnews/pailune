//! Health check ("Doctor") of the game installation: orphan links, stale
//! `.bak` files and a `0.papgt` that disagrees with the archive indexes.
//!
//! `scan` only reads. `repair` acts on the repairable findings, and only
//! when given a `Confirmed` value; it uses the unlink and journal rules of
//! `symlink::undeploy` and the snapshot rules of `backup`.

mod describe;
mod finding;
// Not yet called from the window or the command line: no job runs it yet.
#[allow(dead_code)]
mod repair;
mod rules;
mod scan;
mod walk;

pub use describe::{describe, to_json};
pub use finding::Finding;
pub use scan::scan;

#[cfg(test)]
mod tests;
