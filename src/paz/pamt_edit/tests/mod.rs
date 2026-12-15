//! Tests of the redirected index: the new record, the untouched records and the
//! archive table row.

use super::*;
use crate::paz::pamt;
use crate::paz::write::{Packed, build};
use std::collections::BTreeMap;

#[test]
fn redirected_records_point_into_the_added_archive() {
    let file = |vpath: &str, data: &[u8]| Packed {
        vpath: vpath.into(),
        stored: data.to_vec(),
        orig_size: data.len() as u32,
        flags: 0,
    };
    let vanilla = build(vec![
        file("gamedata/bin/a.body", b"aaaa"),
        file("gamedata/bin/b.body", b"bbbb"),
        file("ui/c.css", b"cc"),
    ]);
    let entry = Entry {
        offset: 32,
        stored_size: 7,
        orig_size: 9,
        flags: 2,
    };
    let added = AddedPaz {
        crc: 0xABCD,
        size: 64,
    };
    let redirects = BTreeMap::from([("gamedata/bin/b.body".to_string(), entry)]);
    let (index, number) = redirect(&vanilla.pamt, added, &redirects).unwrap();
    assert_eq!(number, 1);
    let parsed = pamt::parse("", &index).unwrap();
    let b = parsed.files["gamedata/bin/b.body"];
    assert_eq!(
        (b.paz_index, b.offset, b.stored_size, b.orig_size, b.flags),
        (1, 32, 7, 9, 2)
    );
    let before = pamt::parse("", &vanilla.pamt).unwrap();
    assert_eq!(
        parsed.files["gamedata/bin/a.body"],
        before.files["gamedata/bin/a.body"]
    );
    assert_eq!(parsed.files["ui/c.css"], before.files["ui/c.css"]);
    assert_eq!(parsed.pazs.len(), 2);
    assert_eq!(
        (
            parsed.pazs[1].index,
            parsed.pazs[1].crc,
            parsed.pazs[1].size
        ),
        (1, 0xABCD, 64)
    );
    // Only the archive table, the record and the checksum differ.
    assert_eq!(index.len(), vanilla.pamt.len() + 12);
    let missing = BTreeMap::from([("nope/x".to_string(), entry)]);
    assert!(redirect(&vanilla.pamt, added, &missing).is_err());
}

mod refusal;
