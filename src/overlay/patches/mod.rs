//! Applying byte-patch JSON mods to vanilla game data for the overlay.

mod apply;
mod read;
mod text;
mod types;

pub use apply::apply_all;
pub use read::read_all;
pub(super) use read::resolve;
pub(super) use read::vanilla_bytes;
pub use read::wanted;
pub use text::apply_text;
pub use types::ModPatch;
pub use types::PatchNote;

#[cfg(test)]
pub(crate) mod tests;
