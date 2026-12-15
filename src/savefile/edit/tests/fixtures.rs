//! Fixture save bodies for the edit tests: two objects and a pouch.

use crate::savefile::encode;

use crate::savefile::{HEADER, Header};

/// A save with two `Pouch` objects in the TOC to verify multi-object offset shifts.
pub(crate) fn two_object_save() -> Vec<u8> {
    let text = |s: &str| [&(s.len() as u32).to_le_bytes()[..], s.as_bytes()].concat();
    let mut body = super::super::super::body::MAGIC.to_vec();
    body.resize(0x0E, 0);
    body.extend([1u16, 0, 1].iter().flat_map(|v| v.to_le_bytes()));
    body.extend(text("Pouch"));
    body.extend(3u16.to_le_bytes());
    // field 0: _money (kind 0, size 8)
    body.extend(text("_money"));
    body.extend(text("uint64"));
    body.extend(0u16.to_le_bytes());
    body.extend(8u16.to_le_bytes());
    body.extend(0u32.to_le_bytes());
    // field 1: _note (kind 1, size 1)
    body.extend(text("_note"));
    body.extend(text("string"));
    body.extend(1u16.to_le_bytes());
    body.extend(1u16.to_le_bytes());
    body.extend(0u32.to_le_bytes());
    // field 2: _isNew (kind 0, size 1)
    body.extend(text("_isNew"));
    body.extend(text("bool"));
    body.extend(0u16.to_le_bytes());
    body.extend(1u16.to_le_bytes());
    body.extend(0u32.to_le_bytes());

    let make_pouch = |money: u64, note: &[u8], is_new: u8| {
        let mut out = Vec::new();
        out.extend(&[1u8, 0, 0b111]); // mask_len = 1, mask = [0b111]
        out.extend(0u32.to_le_bytes()); // reserved
        out.extend(money.to_le_bytes());
        out.extend((note.len() as u32).to_le_bytes());
        out.extend(note);
        out.push(is_new);
        out
    };

    let obj1 = make_pouch(100, b"Gold", 1);
    let obj2 = make_pouch(200, b"Silver", 0);
    let stream_size = (obj1.len() + obj2.len()) as u32;
    body.extend([0u32, 2, stream_size].iter().flat_map(|v| v.to_le_bytes()));
    let offset1 = body.len() as u32 + 40;
    let offset2 = offset1 + obj1.len() as u32;
    body.extend(
        [0u32, 0, 0, offset1, obj1.len() as u32]
            .iter()
            .flat_map(|v| v.to_le_bytes()),
    );
    body.extend(
        [0u32, 0, 0, offset2, obj2.len() as u32]
            .iter()
            .flat_map(|v| v.to_le_bytes()),
    );
    body.extend(obj1);
    body.extend(obj2);
    let mut raw = vec![0u8; HEADER];
    raw[..4].copy_from_slice(b"SAVE");
    raw[4..6].copy_from_slice(&2u16.to_le_bytes());
    let template = Header {
        version: 2,
        uncompressed: 0,
        payload: 0,
        nonce: [5; 16],
        hmac: [0; 32],
        raw,
    };
    encode(&template, &body, [5; 16]).unwrap()
}

/// A save with one `Pouch { _money: uint64 = 250, _isNew: bool = true }`.
pub(crate) fn pouch_save() -> Vec<u8> {
    let text = |s: &str| [&(s.len() as u32).to_le_bytes()[..], s.as_bytes()].concat();
    let mut body = super::super::super::body::MAGIC.to_vec();
    body.resize(0x0E, 0);
    body.extend([1u16, 0, 1].iter().flat_map(|v| v.to_le_bytes()));
    body.extend(text("Pouch"));
    body.extend(2u16.to_le_bytes());
    for (name, ty, size) in [("_money", "uint64", 8u16), ("_isNew", "bool", 1)] {
        body.extend(text(name));
        body.extend(text(ty));
        body.extend(0u16.to_le_bytes());
        body.extend(size.to_le_bytes());
        body.extend(0u32.to_le_bytes());
    }
    body.extend([0u32, 1, 0].iter().flat_map(|v| v.to_le_bytes()));
    let object = [&[1u8, 0, 0b11][..], &[0; 4], &250u64.to_le_bytes(), &[1]].concat();
    let offset = body.len() as u32 + 20;
    let toc = [0u32, 0, 0, offset, object.len() as u32];
    body.extend(toc.iter().flat_map(|v| v.to_le_bytes()));
    body.extend(object);
    let mut raw = vec![0u8; HEADER];
    raw[..4].copy_from_slice(b"SAVE");
    raw[4..6].copy_from_slice(&2u16.to_le_bytes());
    let template = Header {
        version: 2,
        uncompressed: 0,
        payload: 0,
        nonce: [3; 16],
        hmac: [0; 32],
        raw,
    };
    encode(&template, &body, [3; 16]).unwrap()
}
