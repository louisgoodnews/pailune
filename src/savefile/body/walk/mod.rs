//! Decoding objects with the engine's exact layout. A decode is accepted
//! only when it consumes every byte of the object, so a misunderstanding of
//! the format shows up as a rejected object instead of wrong values.
//!
//! Object: `u16 mask_len, mask[mask_len], u32 reserved`, then the fields in
//! schema order. Absent fields write nothing, except arrays and lists
//! (kinds 3, 6, 7), which write one `0x01` byte. Present fields:
//! * 0, 2 — `size` bytes;
//! * 1 — `u32 count`, `count * size` bytes;
//! * 3 — `0x00`, `u32 count`, `count * size` bytes;
//! * 4, 5 — an embedded object: `u16 mask_len, mask, u16 type, u8, u32,
//!   u32, u32 offset`, then `u32 reserved`, its fields and `u32 size`
//!   (kind 5 may have up to 8 bytes before the header);
//! * 6, 7 — `0x00`, `u32 count`, 13 bytes, then `count` embedded objects.

mod embedded;
mod fields;
mod object;
mod types;

use embedded::embedded;
use fields::fields;
pub use object::enclosing_size_trailers;
pub use object::object;
use types::MAX_DEPTH;
pub use types::Object;
pub use types::Value;
use types::bad;
