//! Converts field values to and from bytes, by the field's meaning, shape and size.

mod decode;
mod encode;

pub use decode::decode;
pub use encode::encode;
