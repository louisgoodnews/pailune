//! Finds where each field of a record payload starts and ends, by the layout's
//! shapes.

use super::schema::{Field, Table};

/// Little-endian u32 at `at` of `data`, as a usize, if the four bytes are there.
pub fn u32_at(data: &[u8], at: usize) -> Option<usize> {
    data.get(at..at + 4)
        .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize)
}

/// End of one value of `shape` starting at `at`.
pub fn skip(shape: &str, data: &[u8], at: usize) -> Option<usize> {
    let string = |at: usize| {
        u32_at(data, at)
            .and_then(|n| at.checked_add(4 + n))
            .filter(|e| *e <= data.len())
    };
    let end = match shape.split_once(':') {
        Some(("fixed", n)) => at + n.parse::<usize>().ok()?,
        None if shape == "str" => string(at)?,
        None if shape == "loc" => string(at + 9)?,
        Some(("list", elem)) => {
            let count = u32_at(data, at)?;
            let mut pos = at + 4;
            match elem.parse::<usize>() {
                Ok(size) => pos = pos.checked_add(count.checked_mul(size)?)?,
                Err(_) => {
                    for _ in 0..count {
                        pos = skip(elem, data, pos)?;
                    }
                }
            }
            pos
        }
        _ => return None,
    };
    (end <= data.len()).then_some(end)
}

/// End of one field value, taking nested subfields into account.
pub fn skip_field(field: &Field, data: &[u8], at: usize) -> Option<usize> {
    if field.shape == "struct" {
        let mut pos = at;
        for sub in &field.subfields {
            pos = skip_field(sub, data, pos)?;
        }
        (pos <= data.len()).then_some(pos)
    } else if field.shape == "list:struct" {
        let count = u32_at(data, at)?;
        let mut pos = at + 4;
        for _ in 0..count {
            for sub in &field.subfields {
                pos = skip_field(sub, data, pos)?;
            }
        }
        (pos <= data.len()).then_some(pos)
    } else {
        skip(&field.shape, data, at)
    }
}

/// Field spans `(start, end)` within one record payload; `None` if the
/// layout does not account for every byte (for partial layouts: if the
/// leading fields do not fit).
pub fn spans(table: &Table, payload: &[u8]) -> Option<Vec<(usize, usize)>> {
    let mut at = 0;
    let spans = table
        .fields
        .iter()
        .map(|f| {
            let end = skip_field(f, payload, at)?;
            let span = (at, end);
            at = end;
            Some(span)
        })
        .collect::<Option<Vec<_>>>()?;
    (table.partial || at == payload.len()).then_some(spans)
}
