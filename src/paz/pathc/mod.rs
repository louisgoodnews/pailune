//! `meta/0.pathc`: the global texture header collection (§6).
//!
//! Maps `pa_hash("/" + vpath)` to a DDS header template and the four mip
//! chunk sizes. It has no checksum.

mod edit;
mod key;
mod lookup;
mod serial;
mod types;
#[cfg(test)]
mod tests;

#[cfg(test)]
use edit::DIRECT;
pub use key::key;
pub use serial::{parse, serialize};
pub use types::{Collision, MapEntry, Pathc};
