//! Applying a file patch to plaintext game data.

mod frame;
mod over;
mod spans;

pub(crate) use frame::Frame;
use frame::Resolved;
use frame::describe;
pub use over::apply_over;
pub use spans::spans;

#[cfg(test)]
use super::{ApplyReport, FilePatch};

/// Applies `patch` to `data`. `header` is the table index for entry
/// anchors; `is_table` forbids inserts (they would break the index).
/// Without `allow_partial`, any failing change leaves `data` untouched.
#[cfg(test)]
pub fn apply(
    data: &mut Vec<u8>,
    patch: &FilePatch,
    header: Option<&[u8]>,
    is_table: bool,
    allow_partial: bool,
) -> ApplyReport {
    apply_over(data, patch, header, is_table, allow_partial, None)
}
