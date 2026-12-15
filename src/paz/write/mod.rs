//! Writing a pack group: one `0.paz` plus its `0.pamt` (§5, §7.1).

mod build;
mod names;
mod types;
#[cfg(test)]
mod tests;

pub use build::build;
pub use types::{Group, Packed};
