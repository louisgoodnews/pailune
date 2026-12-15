//! Writing a pack group: one `0.paz` plus its `0.pamt` (§5, §7.1).

mod build;
mod names;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub use build::build;
pub use types::Packed;
