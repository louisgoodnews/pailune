//! The unmodified game archives, as the base for building an overlay.

mod cache;
mod load;
mod query;
mod register;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub use cache::load_cached;
pub use register::register;
pub use types::{Vanilla, Wanted};
