//! Finds the byte spans a patch changes in a file.

use super::super::{Edit, FilePatch};
use super::Frame;
use super::describe;

/// Byte ranges `(start, end, label)` the replacements of `patch` cover in
/// `data` (inserts and unresolvable changes are left out).
pub fn spans(data: &[u8], patch: &FilePatch, header: Option<&[u8]>) -> Vec<(usize, usize, String)> {
    let Some(frame) = Frame::of(data, patch, header) else {
        return Vec::new();
    };
    patch
        .changes
        .iter()
        .filter_map(|c| match &c.edit {
            Edit::Replace { original, patched } => frame.position(c).map(|at| {
                let len = original.as_ref().map_or(patched.len(), Vec::len);
                (at, at + len, describe(c, Some(at)))
            }),
            Edit::Insert { .. } => None,
        })
        .collect()
}
