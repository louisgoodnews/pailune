//! `meta/0.pathc`: the global texture header collection (§6).
//!
//! Maps `pa_hash("/" + vpath)` to a DDS header template and the four mip
//! chunk sizes. It has no checksum.

mod edit;
mod key;
mod lookup;
mod serial;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub use serial::{parse, serialize};
pub use types::Pathc;
