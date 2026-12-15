//! Applies a save edit to the body, rewriting the objects it changes.

use super::super::{SaveFile, body, decode, encode};
use super::SaveEdit;
use super::invalid;
use super::nonce;
use crate::error::Result;

/// The save file `bytes` with `edits` applied, ready to write. Supports both
/// fixed-size and variable-length modifications (B-07 step 4). When values change
/// size or list items are added/removed, all enclosing embedded object size trailers,
/// the table of contents (TOC offsets & sizes), TOC stream size, container unpacked
/// size, and container HMAC-SHA256 are recalculated.
pub fn apply(bytes: &[u8], edits: &[SaveEdit]) -> Result<Vec<u8>> {
    let SaveFile { header, mut body } = decode(bytes)?;
    if edits.is_empty() {
        return Ok(bytes.to_vec());
    }

    // Verify all edits match current content
    for e in edits {
        let end =
            e.at.checked_add(e.old.len())
                .filter(|end| *end <= body.len());
        let current = end.map(|end| &body[e.at..end]);
        if current != Some(e.old.as_slice()) {
            return Err(invalid(format!(
                "{}: the save changed since it was opened — reopen it",
                e.label
            )));
        }
    }

    let all_fixed = edits.iter().all(|e| e.new.len() == e.old.len());
    if all_fixed {
        for e in edits {
            body[e.at..e.at + e.new.len()].copy_from_slice(&e.new);
        }
    } else {
        // Variable-length edits: sort in descending order of `at` so that
        // earlier offsets are preserved as higher offsets shift.
        let mut sorted = edits.to_vec();
        sorted.sort_by_key(|e| std::cmp::Reverse(e.at));

        for e in sorted {
            let delta = e.new.len() as i64 - e.old.len() as i64;
            if delta == 0 {
                body[e.at..e.at + e.new.len()].copy_from_slice(&e.new);
                continue;
            }

            // Parse current body to locate TOC and enclosing objects
            let parsed = body::parse(&body)?;
            let toc_idx = parsed
                .toc
                .iter()
                .position(|entry| {
                    let start = entry.offset as usize;
                    let end = start + entry.size as usize;
                    start <= e.at && e.at <= end
                })
                .ok_or_else(|| invalid(format!("{}: offset outside all TOC objects", e.label)))?;

            let obj = body::walk::object(&parsed, &body, toc_idx)?;
            let trailers = body::walk::enclosing_size_trailers(&obj, e.at);

            // 1. Splice body bytes
            body.splice(e.at..e.at + e.old.len(), e.new.iter().copied());

            // 2. Update enclosing embedded objects' size trailers
            for size_pos in trailers {
                let shifted_pos = (size_pos as i64 + delta) as usize;
                let old_size = u32::from_le_bytes([
                    body[shifted_pos],
                    body[shifted_pos + 1],
                    body[shifted_pos + 2],
                    body[shifted_pos + 3],
                ]);
                let new_size = (old_size as i64 + delta) as u32;
                body[shifted_pos..shifted_pos + 4].copy_from_slice(&new_size.to_le_bytes());
            }

            // 3. Update top-level TOC entry size in body
            let toc_entry_pos = parsed.toc_offset + 12 + toc_idx * 20;
            let old_size = u32::from_le_bytes([
                body[toc_entry_pos + 16],
                body[toc_entry_pos + 17],
                body[toc_entry_pos + 18],
                body[toc_entry_pos + 19],
            ]);
            let new_size = (old_size as i64 + delta) as u32;
            body[toc_entry_pos + 16..toc_entry_pos + 20].copy_from_slice(&new_size.to_le_bytes());

            // 4. Shift subsequent TOC entries' offsets in body
            for (j, entry) in parsed.toc.iter().enumerate() {
                if entry.offset > e.at as u32 {
                    let j_pos = parsed.toc_offset + 12 + j * 20;
                    let old_offset = u32::from_le_bytes([
                        body[j_pos + 12],
                        body[j_pos + 13],
                        body[j_pos + 14],
                        body[j_pos + 15],
                    ]);
                    let new_offset = (old_offset as i64 + delta) as u32;
                    body[j_pos + 12..j_pos + 16].copy_from_slice(&new_offset.to_le_bytes());
                }
            }

            // 5. Update TOC stream_size if set
            let stream_pos = parsed.toc_offset + 8;
            let old_stream = u32::from_le_bytes([
                body[stream_pos],
                body[stream_pos + 1],
                body[stream_pos + 2],
                body[stream_pos + 3],
            ]);
            if old_stream > 0 {
                let new_stream = (old_stream as i64 + delta) as u32;
                body[stream_pos..stream_pos + 4].copy_from_slice(&new_stream.to_le_bytes());
            }
        }
    }

    // Verify rewritten structure parses completely and every object in TOC walks without error
    let parsed = body::parse(&body)?;
    (0..parsed.toc.len()).try_for_each(|i| body::walk::object(&parsed, &body, i).map(drop))?;

    let written = encode(&header, &body, nonce(&header.nonce, &body))?;
    match decode(&written)?.body == body {
        true => Ok(written),
        false => Err(invalid(
            "the rewritten save does not read back the same".into(),
        )),
    }
}
