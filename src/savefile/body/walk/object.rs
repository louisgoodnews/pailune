//! Reads an object at an index of the body, and finds the size trailers that enclose it.

use super::super::{Body, Cursor};
use super::Object;
use super::Value;
use super::bad;
use super::fields;
use crate::error::Result;

/// Decodes the top-level object `index` of the table of contents.
pub fn object(body: &Body, data: &[u8], index: usize) -> Result<Object> {
    let entry = body.toc.get(index).ok_or_else(|| bad("no such entry"))?;
    let (start, end) = (
        entry.offset as usize,
        entry.offset as usize + entry.size as usize,
    );
    let block = data
        .get(..end)
        .ok_or_else(|| bad("entry outside the body"))?;
    let mut c = Cursor {
        data: block,
        pos: start,
    };
    let mask_len = c.u16()? as usize;
    let mask = c.take(mask_len)?.to_vec();
    c.u32()?;
    let fields = fields(body, &mut c, entry.class, &mask, 0)?;
    match c.pos == end {
        true => Ok(Object {
            class: entry.class,
            fields,
            span: start..end,
            payload_start: start,
            size_at: None,
        }),
        false => Err(bad("bytes left over")),
    }
}

/// The embedded objects that a field value holds directly: the object itself, or each item of a list.
fn children_of(value: &Value) -> Vec<&Object> {
    match value {
        Value::Object(child) => vec![child.as_ref()],
        Value::List { items, .. } => items.iter().collect(),
        _ => Vec::new(),
    }
}

/// Offsets of all embedded object size trailers that enclose the body position `at`.
pub fn enclosing_size_trailers(obj: &Object, at: usize) -> Vec<usize> {
    let mut trailers = Vec::new();
    fn recurse(obj: &Object, at: usize, trailers: &mut Vec<usize>) {
        if let Some(size_at) = obj.size_at
            && obj.payload_start <= at
            && at <= size_at
        {
            trailers.push(size_at);
        }
        for child in obj.fields.iter().flat_map(|(_, value)| children_of(value)) {
            recurse(child, at, trailers);
        }
    }
    recurse(obj, at, &mut trailers);
    trailers
}
