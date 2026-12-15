//! DDS textures in the game's "partial" storage (compression type 1, §7.4).
//!
//! The stored payload is the DDS file with up to four leading mips stored as
//! separate chunks (LZ4 or raw) whose sizes are stamped into the header's
//! `reserved1[0..4]`; `dwReserved2` (byte 124) holds a format class.

mod codec;
mod header;
mod layout;
mod template;
#[cfg(test)]
pub(crate) mod tests;

/// Bytes of the per-texture template record in `0.pathc`.
pub const TEMPLATE_SIZE: usize = 148;

pub use codec::{decode, encode_raw};
#[cfg(test)]
use header::HEADER;
pub use header::info;
#[cfg(test)]
use layout::chunk_count;
#[cfg(test)]
pub use layout::{mip_size, raw_chunk_sizes};
pub use template::{default_class, template};
