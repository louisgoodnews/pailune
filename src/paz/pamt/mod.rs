//! `NNNN/0.pamt`: a pack group's index (`docs/paz-format.md` §5).

mod detect;
mod extension;
mod names;
mod parse;
#[cfg(test)]
pub(crate) mod tests;
mod types;
mod varint;

pub(crate) use detect::{detect_folder_format, detect_name_format};
pub(crate) use names::{TrieFormat, resolve_name};
pub use parse::parse;
pub use types::FileRecord;
