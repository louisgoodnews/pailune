//! Pointing a vanilla group index (`0.pamt`) at patched entries in an
//! additional archive of the same group (D-14, `docs/design/in-place.md`).
//! The index stays as the game wrote it except for three things: one more
//! archive in the archive table, the records of the redirected files, and
//! the header checksum. Names, folders and every other record keep their
//! bytes.

mod layout;
mod redirect;
#[cfg(test)]
pub(crate) mod tests;
mod types;

pub use redirect::redirect;
pub use types::{AddedPaz, Entry};
