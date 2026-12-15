//! Reads an object embedded in another object.

use super::super::{Body, Cursor};
use super::MAX_DEPTH;
use super::Object;
use super::bad;
use super::fields;
use super::object;
use crate::error::Result;

/// An embedded object (field of kind 4/5, or list element).
pub(super) fn embedded(body: &Body, c: &mut Cursor, probe: bool, depth: usize) -> Result<Object> {
    // Real saves nest a few levels; a hostile file must not overflow the stack.
    if depth > MAX_DEPTH {
        return Err(bad("objects nested too deeply"));
    }
    let obj_start = c.pos;
    if probe {
        // Kind 5: up to 8 bytes may precede the header; take the first
        // position with a plausible mask length.
        let skip = (0..=8)
            .find(|d| {
                let at = c.pos + d;
                c.data
                    .get(at..at + 2)
                    .is_some_and(|b| (1..=16).contains(&u16::from_le_bytes([b[0], b[1]])))
            })
            .ok_or_else(|| bad("no object header"))?;
        c.take(skip)?;
    }
    let mask_len = c.u16()? as usize;
    if !(1..=16).contains(&mask_len) {
        return Err(bad("mask length"));
    }
    let mask = c.take(mask_len)?.to_vec();
    let class = u32::from(c.u16()?);
    c.take(1 + 4 + 4 + 4)?;
    let payload_start = c.pos;
    c.u32()?;
    let fields = fields(body, c, class, &mask, depth)?;
    let size_pos = c.pos;
    let size = c.u32()? as usize;
    match size == c.pos - 4 - payload_start {
        true => Ok(Object {
            class,
            fields,
            span: obj_start..c.pos,
            payload_start,
            size_at: Some(size_pos),
        }),
        false => Err(bad("embedded size")),
    }
}
