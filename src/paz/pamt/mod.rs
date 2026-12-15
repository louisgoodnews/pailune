//! `NNNN/0.pamt`: a pack group's index (`docs/paz-format.md` §5).

mod names;
mod parse;
mod types;
#[cfg(test)]
mod tests;

pub(crate) use names::full_name;
pub use parse::parse;
pub use types::{FileRecord, Pamt, PazInfo};
