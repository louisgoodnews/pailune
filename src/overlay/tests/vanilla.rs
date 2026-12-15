//! Writes the vanilla game files the overlay test starts from.

use super::texture::dds;
use super::write_group;
use crate::paz::papgt::{self, GroupEntry, Papgt};
use crate::paz::pathc::{self, Pathc};
use std::fs;
use std::path::Path;

/// Writes the vanilla PAPGT, PATHC and archive files and returns their bytes.
pub(super) fn vanilla_game(game: &Path) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
    let vanilla_crc = write_group(
        &game.join("0000"),
        &[
            ("ui/title.html", "<html>vanilla</html>", 0x32),
            ("ui/menu.css", "a{color:red}", 0x02),
        ],
    );
    let table = Papgt {
        format: Default::default(),
        unknown0: 0x12FA,
        unknown1: 2,
        groups: vec![
            GroupEntry {
                is_optional: false,
                lang_mask: 0x7FFF,
                name: "0000".into(),
                pamt_crc: vanilla_crc,
            },
            GroupEntry {
                is_optional: true,
                lang_mask: 0x0080,
                name: "0036".into(),
                pamt_crc: 0,
            },
        ],
    };
    let vanilla_papgt = papgt::serialize(&table).unwrap();
    fs::write(game.join("meta/0.papgt"), &vanilla_papgt).unwrap();
    // A vanilla texture table with one registered texture.
    let mut textures = Pathc::empty();
    crate::overlay::textures::pack("ui/icon.dds", &dds(0xAA), 0x0001, &mut textures).unwrap();
    let vanilla_pathc = pathc::serialize(&textures);
    fs::write(game.join("meta/0.pathc"), &vanilla_pathc).unwrap();
    fs::remove_dir_all(game.join("0036")).unwrap();
    let vanilla_paz = fs::read(game.join("0000/0.paz")).unwrap();
    (vanilla_papgt, vanilla_pathc, vanilla_paz)
}
