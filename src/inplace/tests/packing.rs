//! Tests for packing the archives, redirecting the index and reverting.

use super::super::store::*;

/// A build packs the archives, redirects the index and reverts to vanilla.
#[test]
fn inplace_build_packs_archives_redirects_index_and_reverts_to_vanilla() {
    use crate::paz::papgt::{GroupEntry, Papgt};
    use crate::paz::vanilla::Wanted;
    use crate::paz::vanilla::tests::load;
    use crate::paz::write::{Packed, build as build_paz};
    use std::collections::{BTreeMap, BTreeSet};

    let dir = tempfile::tempdir().unwrap();
    let game = dir.path();
    let data_dir = tempfile::tempdir().unwrap();
    let store = Store {
        root: data_dir.path().join("game-backup"),
    };

    let vanilla_group = build_paz(vec![
        Packed {
            vpath: "sound/dialogue/en/voice.wem".into(),
            stored: b"original voice 12345".to_vec(),
            orig_size: 20,
            flags: 0,
        },
        Packed {
            vpath: "gamedata/item/socket/gem.xml".into(),
            stored: b"<vanilla_socket/>".to_vec(),
            orig_size: 17,
            flags: 0,
        },
    ]);

    let g_dir = game.join("0008");
    std::fs::create_dir_all(&g_dir).unwrap();
    std::fs::write(g_dir.join("0.paz"), &vanilla_group.paz).unwrap();
    std::fs::write(g_dir.join("0.pamt"), &vanilla_group.pamt).unwrap();

    let meta = game.join("meta");
    std::fs::create_dir_all(&meta).unwrap();
    std::fs::write(meta.join("0.paver"), b"v2.3").unwrap();

    let papgt = Papgt {
        format: Default::default(),
        unknown0: 1,
        unknown1: 0,
        groups: vec![GroupEntry {
            is_optional: false,
            lang_mask: 0x7FFF,
            name: "0008".into(),
            pamt_crc: vanilla_group.pamt_crc,
        }],
    };
    let papgt_bytes = crate::paz::papgt::serialize(&papgt).unwrap();
    std::fs::write(meta.join("0.papgt"), &papgt_bytes).unwrap();

    let wanted = Wanted {
        paths: BTreeSet::from([
            "sound/dialogue/en/voice.wem".into(),
            "gamedata/item/socket/gem.xml".into(),
        ]),
        names: BTreeSet::new(),
    };
    let vanilla = load(game, &papgt_bytes, &wanted).unwrap();

    // Staged mod files with modded audio and modded socket xml
    let mod_dir = tempfile::tempdir().unwrap();
    let mod_audio = mod_dir.path().join("new_voice.wem");
    let mod_xml = mod_dir.path().join("modded_socket.xml");
    std::fs::write(&mod_audio, b"MODIFIED DIALOGUE AUDIO").unwrap();
    std::fs::write(&mod_xml, b"<modded_socket_extended/>").unwrap();

    let files = BTreeMap::from([
        ("sound/dialogue/en/voice.wem".into(), mod_audio),
        ("gamedata/item/socket/gem.xml".into(), mod_xml),
    ]);

    // 1. In-place build
    let plan = super::super::build(game, &store, &meta, &vanilla, &files, 100).unwrap();
    assert_eq!(plan.file_count, 2);
    assert_eq!(plan.groups, vec!["0008".to_string()]);
    assert_eq!(plan.links.len(), 1);
    assert_eq!(plan.links[0].target, g_dir.join("1.paz"));

    // Base and version backups exist
    assert!(store.has_base());
    let versions = store.versions();
    assert_eq!(versions.len(), 1);
    assert_eq!(versions[0].number, 1);
    assert_eq!(store.live_state(game).unwrap(), Some(1));

    // Vanilla 0.paz must be completely untouched
    assert_eq!(
        std::fs::read(g_dir.join("0.paz")).unwrap(),
        vanilla_group.paz
    );

    // Group index 0.pamt was updated
    let new_pamt_bytes = std::fs::read(g_dir.join("0.pamt")).unwrap();
    assert_ne!(new_pamt_bytes, vanilla_group.pamt);
    let parsed_pamt = crate::paz::pamt::parse("", &new_pamt_bytes).unwrap();
    let voice_rec = &parsed_pamt.files["sound/dialogue/en/voice.wem"];
    assert_eq!(voice_rec.paz_index, 1);
    let xml_rec = &parsed_pamt.files["gamedata/item/socket/gem.xml"];
    assert_eq!(xml_rec.paz_index, 1);

    // Content in the added archive matches
    let added_paz_bytes = std::fs::read(&plan.links[0].source).unwrap();
    let stored_voice = &added_paz_bytes
        [voice_rec.offset as usize..(voice_rec.offset + voice_rec.stored_size) as usize];
    assert_eq!(stored_voice, b"MODIFIED DIALOGUE AUDIO");

    // 0.papgt has updated pamt_crc
    let new_papgt_bytes = std::fs::read(meta.join("0.papgt")).unwrap();
    let parsed_papgt = crate::paz::papgt::parse(&new_papgt_bytes).unwrap();
    assert_eq!(parsed_papgt.groups[0].pamt_crc, parsed_pamt.crc);

    // 2. In-place revert
    super::super::revert(game, &store).unwrap();
    assert_eq!(store.live_state(game).unwrap(), Some(0));
    assert_eq!(
        std::fs::read(g_dir.join("0.pamt")).unwrap(),
        vanilla_group.pamt
    );
    assert_eq!(std::fs::read(meta.join("0.papgt")).unwrap(), papgt_bytes);
}
