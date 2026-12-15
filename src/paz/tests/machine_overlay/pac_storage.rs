//! Research on how vanilla `.pac` meshes are stored in the installed game.

use crate::paz::pamt::FileRecord;
use crate::paz::{extract, pamt, papgt};
use std::fs;
use std::path::Path;

/// How vanilla `.pac` meshes are stored: flags, stored vs. original size,
/// and the first bytes of a type-1 entry (research for new meshes).
#[test]
#[ignore = "reads the local game installation"]
fn vanilla_pac_storage() {
    let game = crate::steam::library::find_game(crate::config::CRIMSON_DESERT_APP_ID).unwrap();
    let table = papgt::parse(&fs::read(game.join("meta/0.papgt.bak")).unwrap()).unwrap();
    let mut stats = std::collections::BTreeMap::<u16, (usize, usize)>::new();
    let mut samples = 0;
    for group in table.groups.iter().map(|g| g.name.clone()) {
        scan_group(&game, &group, &mut stats, &mut samples);
    }
    stats
        .iter()
        .for_each(|(f, (n, same))| println!("flags {f:#06x}: {n} .pac, {same} stored == orig"));
}

/// Counts the `.pac` files of one group by flags, and decodes the first few stored ones.
fn scan_group(
    game: &Path,
    group: &str,
    stats: &mut std::collections::BTreeMap<u16, (usize, usize)>,
    samples: &mut usize,
) {
    let dir = game.join(group);
    let Ok(index) = fs::read(dir.join("0.pamt"))
        .map_err(|_| ())
        .and_then(|b| pamt::parse(group, &b).map_err(|_| ()))
    else {
        return;
    };
    for (vpath, record) in index.files.iter().filter(|(p, _)| p.ends_with(".pac")) {
        if record.flags == 0 {
            println!("plain: {group}/{vpath} {record:?}");
        }
        let entry = stats.entry(record.flags).or_default();
        entry.0 += 1;
        entry.1 += usize::from(record.stored_size == record.orig_size);
        if record.flags & 0x0F == 1 && *samples < 4 {
            *samples += 1;
            decode_sample(&dir, group, vpath, record);
        }
    }
}

/// Prints the stored bytes of one archived file, and what decoding them gives.
fn decode_sample(dir: &Path, group: &str, vpath: &str, record: &FileRecord) {
    let stored = extract::read_stored(dir, record).unwrap();
    println!(
        "{group}/{vpath}: stored {} orig {} head {:02x?}",
        record.stored_size,
        record.orig_size,
        &stored[..48.min(stored.len())]
    );
    match extract::decode(vpath, record, stored.clone()) {
        Ok(d) => println!(
            "  decodes to {} bytes, head {:02x?}",
            d.len(),
            &d[..32.min(d.len())]
        ),
        Err(e) => println!("  decode: {e}"),
    }
}
