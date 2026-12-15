//! Reads the fields of a save object, using the presence mask.

use super::super::{Body, Cursor, TypeDef};
use super::Value;
use super::bad;
use super::embedded;
use crate::error::Result;

/// Whether bit `i` of the presence mask is set.
fn present(mask: &[u8], i: usize) -> bool {
    mask.get(i / 8).is_some_and(|b| b & (1 << (i % 8)) != 0)
}

/// Checks the absence marker of an absent field: kinds 3, 6 and 7 carry a marker byte of 1.
fn absence_marker(kind: u16, c: &mut Cursor) -> Result<()> {
    if matches!(kind, 3 | 6 | 7) && c.take(1)? != [1] {
        return Err(bad("missing absence marker"));
    }
    Ok(())
}

/// The value of one present field of the given kind and size, read at the cursor.
fn field_value(body: &Body, c: &mut Cursor, kind: u16, size: usize, depth: usize) -> Result<Value> {
    Ok(match kind {
        0 | 2 if size > 0 => Value::Scalar {
            at: c.pos,
            bytes: c.take(size)?.to_vec(),
        },
        1 if size > 0 => {
            let at = c.pos;
            let count = c.u32()?;
            Value::Items {
                at,
                count_at: at,
                count,
                element_size: size,
                data: c.take(count as usize * size)?.to_vec(),
            }
        }
        3 if size > 0 => {
            let at = c.pos;
            let [0] = c.take(1)? else {
                return Err(bad("array tag"));
            };
            let count_at = c.pos;
            let count = c.u32()?;
            Value::Items {
                at,
                count_at,
                count,
                element_size: size,
                data: c.take(count as usize * size)?.to_vec(),
            }
        }
        4 | 5 => Value::Object(Box::new(embedded(body, c, kind == 5, depth + 1)?)),
        6 | 7 => {
            let at = c.pos;
            let [0] = c.take(1)? else {
                return Err(bad("list tag"));
            };
            let count_at = c.pos;
            let count = c.u32()?;
            c.take(13)?;
            let items = (0..count)
                .map(|_| embedded(body, c, false, depth + 1))
                .collect::<Result<Vec<_>>>()?;
            Value::List {
                at,
                count_at,
                items,
            }
        }
        _ => return Err(bad("unknown field kind")),
    })
}

/// Reads the fields of `class` at the cursor.
pub(super) fn fields(
    body: &Body,
    c: &mut Cursor,
    class: u32,
    mask: &[u8],
    depth: usize,
) -> Result<Vec<(usize, Value)>> {
    let def: &TypeDef = body
        .types
        .get(class as usize)
        .ok_or_else(|| bad("unknown type"))?;
    let mut out = Vec::new();
    for (i, f) in def.fields.iter().enumerate() {
        if !present(mask, i) {
            absence_marker(f.kind, c)?;
            continue;
        }
        let size = f.size as usize;
        let value = field_value(body, c, f.kind, size, depth)?;
        out.push((i, value));
    }
    Ok(out)
}
