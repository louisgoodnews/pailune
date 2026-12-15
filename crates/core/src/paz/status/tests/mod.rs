use super::*;
use crate::paz::papgt::{GroupEntry, Papgt, serialize};

#[test]
fn reports_inactive_overlay_folders() {
    let tmp = tempfile::tempdir().unwrap();
    let game = tmp.path();
    let table = Papgt {
        format: Default::default(),
        unknown0: 1,
        unknown1: 2,
        groups: vec![GroupEntry {
            is_optional: false,
            lang_mask: 0x7FFF,
            name: "0000".into(),
            pamt_crc: 0,
        }],
    };
    fs::create_dir_all(game.join("meta")).unwrap();
    fs::write(game.join("meta/0.papgt"), serialize(&table).unwrap()).unwrap();
    fs::write(
        game.join("meta/0.paver"),
        [2, 0, 3, 0, 2, 0, 0xE3, 0xCC, 0x19, 0xCB],
    )
    .unwrap();
    ["0000", "dmmsa"].iter().for_each(|g| {
        fs::create_dir_all(game.join(g)).unwrap();
        fs::write(game.join(g).join("0.pamt"), b"x").unwrap();
    });
    let status = inspect(game);
    assert_eq!(status.version.as_deref(), Some("2.3.2"));
    assert_eq!(
        (status.registered, status.unregistered),
        (1, vec!["dmmsa".to_string()])
    );
}
