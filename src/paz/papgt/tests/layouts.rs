//! Both `0.papgt` layouts: the current one is read, the legacy one still is,
//! and the current one is never written.

use super::*;
use crate::paz::write::{self, Packed};

/// A current-layout table: `header`, one entry per group, then the string
/// table and a 64-byte trailer. The group count is implied by `groups`.
fn current_file(header: u32, groups: &[(bool, u16, &str, u32)], trailer: u8) -> Vec<u8> {
    let mut table = Vec::new();
    let offsets: Vec<u32> = groups
        .iter()
        .map(|(_, _, name, _)| {
            let at = table.len() as u32;
            table.extend(name.as_bytes());
            table.push(0);
            at
        })
        .collect();
    let mut out = header.to_le_bytes().to_vec();
    for ((optional, lang, _, crc), offset) in groups.iter().zip(offsets) {
        out.push(*optional as u8);
        out.extend(lang.to_le_bytes());
        out.push(0);
        out.extend(offset.to_le_bytes());
        out.extend(crc.to_le_bytes());
    }
    out.extend((table.len() as u32).to_le_bytes());
    out.extend(table);
    out.extend([trailer; 64]);
    out
}

fn sample_groups() -> Vec<(bool, u16, &'static str, u32)> {
    vec![
        (false, 0x7FFF, "0000", 0x728E_5337),
        (true, 0x0080, "dmmsa", 7),
        (false, 0x3FFF, "0008", 0xDEAD_BEEF),
    ]
}

#[test]
fn parses_the_current_layout() {
    let file = current_file(0x0227_1B46, &sample_groups(), 0xAB);
    let table = parse(&file).unwrap();
    assert_eq!(table.format, PapgtFormat::Current);
    assert_eq!(table.unknown0, 0x0227_1B46);
    let names: Vec<&str> = table.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(names, ["0000", "dmmsa", "0008"]);
    assert!(table.groups[1].is_optional);
    assert_eq!(table.groups[2].lang_mask, 0x3FFF);
    assert_eq!(table.groups[0].pamt_crc, 0x728E_5337);
}

#[test]
fn current_layout_length_matches_the_documented_rule() {
    let file = current_file(1, &sample_groups(), 0);
    let n = sample_groups().len();
    let table_size = u32::from_le_bytes(file[4 + 12 * n..8 + 12 * n].try_into().unwrap()) as usize;
    assert_eq!(4 + 12 * n + 4 + table_size + 64, file.len());
}

#[test]
fn current_layout_with_wrong_length_is_refused_as_today() {
    let mut file = current_file(1, &sample_groups(), 0);
    file.pop();
    let err = parse(&file).unwrap_err().to_string();
    assert!(err.contains("0.papgt checksum mismatch"), "{err}");
}

#[test]
fn current_layout_with_a_dangling_name_offset_is_refused() {
    let mut file = current_file(1, &sample_groups(), 0);
    let offset_at = 4 + 4;
    file[offset_at..offset_at + 4].copy_from_slice(&0x00FF_FFFFu32.to_le_bytes());
    assert!(parse(&file).is_err());
}

#[test]
fn legacy_layout_still_parses_as_legacy() {
    let bytes = serialize(&Papgt {
        unknown0: 0x12FA,
        unknown1: 2,
        groups: vec![GroupEntry {
            is_optional: false,
            lang_mask: 0x7FFF,
            name: "0000".into(),
            pamt_crc: 1,
        }],
        format: PapgtFormat::Legacy,
    })
    .unwrap();
    assert_eq!(parse(&bytes).unwrap().format, PapgtFormat::Legacy);
}

#[test]
fn group_crc_matches_the_group_index_header() {
    let files = vec![Packed {
        vpath: "root.txt".into(),
        stored: b"top level".to_vec(),
        orig_size: 9,
        flags: 0,
    }];
    let group = write::build(files);
    let file = current_file(1, &[(false, 0x7FFF, "0000", group.pamt_crc)], 0);
    let table = parse(&file).unwrap();
    let header_crc = u32::from_le_bytes(group.pamt[0..4].try_into().unwrap());
    assert_eq!(table.groups[0].pamt_crc, header_crc);
}

#[test]
fn writing_a_current_table_is_refused() {
    let table = parse(&current_file(1, &sample_groups(), 0)).unwrap();
    let err = serialize(&table).unwrap_err().to_string();
    assert!(err.contains("current game layout"), "{err}");
}
