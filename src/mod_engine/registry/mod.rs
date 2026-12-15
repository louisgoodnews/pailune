//! Pure transformations of the mod [`Registry`] plus staging reconciliation.

mod arrange;
mod merge;
mod scan;
#[cfg(test)]
pub(crate) mod tests;
mod toggle;

pub use arrange::arranged;
use arrange::map_named;
pub use arrange::moved;
pub use merge::merge;
#[cfg(test)]
pub use merge::sync;
pub(crate) use scan::discovered;
pub use scan::scan;
pub use toggle::with_all;
pub use toggle::with_enabled;
pub use toggle::with_variant;
pub use toggle::without;
