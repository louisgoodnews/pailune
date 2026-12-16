//! Dry run of the JSON test mods against the installed game's tables, in memory.

use super::game_dir;
use crate::paz::{extract, pamt};
use std::fs;

/// Dry run of JSON test mods in `PYLUNE_TEST_MODS=<dir>` against the
/// installed game's tables, in memory: every change must resolve and match.
#[test]
#[ignore = "reads the local game installation"]
fn test_mods_apply_to_the_real_tables() {
    let Ok(dir) = std::env::var("PYLUNE_TEST_MODS") else {
        return;
    };
    let group = game_dir().join("0008");
    let index = pamt::parse("0008", &fs::read(group.join("0.pamt")).unwrap()).unwrap();
    let read = |p: &str| extract::extract(&group, p, &index.files[p]).unwrap();
    // Mods offering alternative JSON files, as the details panel will.
    fs::read_dir(&dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .for_each(|e| {
            let options = crate::mod_engine::variants::titled(&e.path());
            println!(
                "{}: {} option(s) {options:?}",
                e.file_name().to_string_lossy(),
                options.len()
            );
        });
    let files = walkdir::WalkDir::new(dir)
        .into_iter()
        .filter_map(|e| e.ok());
    files
        .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
        .for_each(|e| {
            let parsed =
                crate::patch::parse::parse(&fs::read_to_string(e.path()).unwrap()).unwrap();
            parsed.patches.iter().for_each(|p| {
                let stem = p
                    .game_file
                    .rsplit('/')
                    .next()
                    .unwrap()
                    .split('.')
                    .next()
                    .unwrap();
                let path = format!("gamedata/binarystaticinfo__/bin/{stem}.staticinfobody");
                let mut body = read(&path);
                let head = read(&path.replace("staticinfobody", "staticinfoheader"));
                // Format-3 intents become byte changes first, as on Apply.
                let (p, unresolved) =
                    crate::tables::format3::with_fields(p, &path, Some(&head), &body);
                let report =
                    crate::patch::apply::apply_over(&mut body, &p, Some(&head), true, false, None);
                println!(
                    "{}: {} applied, failed {:?} {:?}",
                    e.path().display(),
                    report.applied,
                    &report.failed[..report.failed.len().min(3)],
                    &unresolved[..unresolved.len().min(3)]
                );
                assert!(unresolved.is_empty() && report.failed.is_empty());
                assert_eq!(report.applied, p.changes.len());
            });
        });
}
