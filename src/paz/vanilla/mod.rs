//! The unmodified game archives, as the base for building an overlay.

mod cache;
mod load;
mod query;
mod register;
mod types;

pub use cache::load_cached;
pub use load::load;
pub use register::{OVERLAY_LANG, register};
pub use types::{Vanilla, Wanted};
