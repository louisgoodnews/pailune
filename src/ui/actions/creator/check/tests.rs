//! Creator dry run: a refused change blocks Apply, a clean change passes, and nothing is written.

use super::super::apply::Staged;
use super::super::apply::blocked;
use super::{Check, check_staged, refusal};
use std::fs;
use std::path::{Path, PathBuf};

/// A format-3 mod that sets a field no table in the game folder can resolve.
const REFUSED: &str = r#"{"format":3,"targets":[{"target":"gamedata/binarystaticinfo__/bin/wantedinfo.staticinfobody","intents":[{"entry":"target_01","field":"_increasePrice","op":"set","new":9999}]}]}"#;

/// A byte patch whose original bytes match the game file, so the change is verified.
const CLEAN: &str = r#"{"patches":[{"game_file":"gamedata/x.bin","changes":[{"label":"bump","offset":1,"original":"2030","patched":"aabb"}]}]}"#;

/// Writes a game folder with one plain file, and a staged mod folder holding `field` text.
fn fixture(field: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().expect("tempdir");
    let game = tmp.path().join("game");
    fs::create_dir_all(game.join("gamedata")).unwrap();
    fs::write(game.join("gamedata/x.bin"), [0x10, 0x20, 0x30, 0x40]).unwrap();
    let bin = game.join("gamedata/binarystaticinfo__/bin");
    fs::create_dir_all(&bin).unwrap();
    fs::write(bin.join("wantedinfo.staticinfobody"), [0u8; 8]).unwrap();
    let mod_dir = tmp.path().join("staging").join("Mod");
    fs::create_dir_all(&mod_dir).unwrap();
    fs::write(mod_dir.join("mod.field.json"), field).unwrap();
    (tmp, game, mod_dir)
}

/// Every file under `root` with its bytes, to prove a check wrote nothing.
fn snapshot(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                stack.push(path);
            } else {
                out.push((path.clone(), fs::read(&path).unwrap()));
            }
        }
    }
    out.sort();
    out
}

/// A refused change blocks Apply and the message names the reason.
#[test]
fn refused_change_blocks_apply_with_reason() {
    let (_tmp, game, mod_dir) = fixture(REFUSED);
    let check = check_staged(&mod_dir, &game).expect("checks");
    let reason = refusal(&check.dry).expect("refused");
    assert!(reason.contains("1 refused"), "{reason}");
    assert!(reason.contains("table"), "{reason}");

    let staged = Staged {
        title: "Test Mod".into(),
        mod_name: "Test_Mod".into(),
        check,
    };
    let msg = blocked(&staged).expect("blocked");
    assert!(msg.starts_with("Apply blocked for 'Test Mod'"), "{msg}");
    assert!(msg.contains("refused"), "{msg}");
}

/// A clean change passes, and its line shows the check result.
#[test]
fn clean_change_passes_with_its_result_listed() {
    let (_tmp, game, mod_dir) = fixture(CLEAN);
    let check = check_staged(&mod_dir, &game).expect("checks");
    assert_eq!(refusal(&check.dry), None);
    assert_eq!(check.dry.passed, 1);
    assert_eq!(check.lines.len(), 1);
    assert!(check.lines[0].contains("bump: ok"), "{:?}", check.lines);

    let staged = Staged {
        title: "Test Mod".into(),
        mod_name: "Test_Mod".into(),
        check,
    };
    assert_eq!(blocked(&staged), None);
}

/// The dry run only reads: the game folder and the staged mod are byte-for-byte unchanged.
#[test]
fn dry_run_does_not_write() {
    for field in [REFUSED, CLEAN] {
        let (_tmp, game, mod_dir) = fixture(field);
        let game_before = snapshot(&game);
        let mod_before = snapshot(&mod_dir);
        let _check: Check = check_staged(&mod_dir, &game).expect("checks");
        assert_eq!(snapshot(&game), game_before);
        assert_eq!(snapshot(&mod_dir), mod_before);
    }
}
