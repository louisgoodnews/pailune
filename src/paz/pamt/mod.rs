//! `NNNN/0.pamt`: a pack group's index (`docs/paz-format.md` §5).

mod names;
mod parse;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub(crate) use names::full_name;
pub use parse::parse;
pub use types::FileRecord;
#[cfg(test)]
pub use types::PazInfo;
