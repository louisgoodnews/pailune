//! The unmodified game archives, as the base for building an overlay.

mod cache;
mod load;
mod query;
mod register;
mod types;

pub use cache::load_cached;
#[cfg(test)]
pub use load::load;
pub use register::register;
pub use types::{Vanilla, Wanted};
