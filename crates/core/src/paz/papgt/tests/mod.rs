use super::*;

#[test]
fn round_trips_and_detects_corruption() {
    let table = Papgt {
        format: Default::default(),
        unknown0: 0x12FA,
        unknown1: 2,
        groups: vec![
            GroupEntry {
                is_optional: false,
                lang_mask: 0x7FFF,
                name: "0000".into(),
                pamt_crc: 0x728E_5337,
            },
            GroupEntry {
                is_optional: true,
                lang_mask: 0x0080,
                name: "dmmsa".into(),
                pamt_crc: 7,
            },
        ],
    };
    let bytes = serialize(&table).unwrap();
    assert_eq!(parse(&bytes).unwrap(), table);
    assert_eq!(
        serialize(&parse(&bytes).unwrap()).unwrap(),
        bytes,
        "byte-identical"
    );
    let mut broken = bytes.clone();
    *broken.last_mut().unwrap() ^= 1;
    assert!(parse(&broken).is_err());
}

mod layouts;
