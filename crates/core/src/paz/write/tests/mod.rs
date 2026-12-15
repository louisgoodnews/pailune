//! Tests of a written group: it parses, and every file extracts to its input.

use super::*;
use crate::paz::hash::pa_hash;
use crate::paz::{encode::encode, extract::decode, pamt};

#[test]
fn written_groups_parse_and_extract() {
    let inputs = [
        (
            "ui/xml/gamemain/play/view.html",
            b"<html>radial</html>".repeat(30),
            0x32u16,
        ),
        (
            "ui/xml/gamemain/play/view.css",
            b"body{color:red}".to_vec(),
            0x02,
        ),
        ("ui/inputmap_common.xml", b"<map/>".to_vec(), 0x30),
        ("root.txt", b"top level".to_vec(), 0x00),
    ];
    let files = inputs
        .iter()
        .map(|(vpath, data, flags)| Packed {
            vpath: vpath.to_string(),
            stored: encode(vpath, data, *flags).unwrap(),
            orig_size: data.len() as u32,
            flags: *flags,
        })
        .collect();
    let group = build(files);
    assert_eq!(group.paz.len() % 16, 0);
    let index = pamt::parse("", &group.pamt).unwrap();
    assert_eq!(index.crc, group.pamt_crc);
    assert_eq!(index.pazs[0].crc, pa_hash(&group.paz));
    inputs.iter().for_each(|(vpath, data, _)| {
        let rec = index.files[*vpath];
        assert_eq!(rec.offset % 16, 0);
        let stored =
            group.paz[rec.offset as usize..(rec.offset + rec.stored_size) as usize].to_vec();
        assert_eq!(&decode(vpath, &rec, stored).unwrap(), data, "{vpath}");
    });
}
