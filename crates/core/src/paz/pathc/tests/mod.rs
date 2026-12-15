//! Tests of the texture table: sorted upserts, lookups and the byte round trip.

use super::edit::DIRECT;
use super::key::key;
use super::types::MapEntry;

use super::*;

#[test]
fn upserts_keep_the_table_sorted_and_round_trip() {
    let mut table = Pathc {
        unknown: [0, 0],
        record_size: 4,
        records: vec![b"AAAA".to_vec()],
        hashes: vec![key("ui/a.dds")],
        map: vec![MapEntry {
            selector: DIRECT,
            m: [1, 1, 0, 0],
        }],
        collisions: vec![],
        blob: vec![],
    };
    table.upsert("ui/b.dds", b"BBBB", [5, 6, 0, 0]).unwrap();
    table.upsert("ui/a.dds", b"BBBB", [7, 7, 0, 0]).unwrap();
    assert_eq!(table.records.len(), 2, "identical templates are shared");
    assert!(table.hashes.windows(2).all(|w| w[0] < w[1]));
    assert_eq!(table.lookup("UI/A.dds"), Some((&b"BBBB"[..], [7, 7, 0, 0])));
    let bytes = serialize(&table);
    assert_eq!(parse(&bytes).unwrap(), table);
    assert!(table.upsert("ui/c.dds", b"toolong", [0; 4]).is_err());
}
