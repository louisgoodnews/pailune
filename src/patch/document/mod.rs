//! Editing JSON mod files in place (the JSON editor in the details panel):
//! checking a text the way Apply reads it, changing one value of one change,
//! and showing byte strings as the little-endian numbers they usually are.

mod format;
mod set;
mod slot;

pub use format::hex;
pub use format::number;
pub use format::number_bytes;
pub use format::pretty;
#[cfg(test)]
use serde_json::Value;
pub use set::rebase_offset;
pub use set::set;
use slot::PATCHED_KEYS;
pub use slot::Slot;
pub use slot::check;

#[cfg(test)]
pub(crate) mod tests;
