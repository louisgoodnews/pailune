//! Tests for rolling back to a recorded in-place version. Temporary folders only.

use crate::inplace::rollback;
use crate::inplace::store::{Snapshot, Store, Stored};

/// A store with the vanilla base and versions 1 and 2; the game folder holds version 2.
fn fixture() -> (tempfile::TempDir, tempfile::TempDir, Store, String) {
    let game = tempfile::tempdir().unwrap();
    let data = tempfile::tempdir().unwrap();
    let store = Store {
        root: data.path().join("game-backup"),
    };
    let files = |text: &str| {
        vec![
            (
                "meta/0.papgt".to_string(),
                format!("papgt {text}").into_bytes(),
            ),
            (
                "0008/0.pamt".to_string(),
                format!("index {text}").into_bytes(),
            ),
        ]
    };
    let snap = |label: &str, files: Vec<(String, Vec<u8>)>, links: Vec<Stored>| Snapshot {
        label: label.into(),
        game_build: "0203".into(),
        files,
        archives: Vec::new(),
        links,
    };
    store
        .save(true, snap("base", files("vanilla"), Vec::new()), 1)
        .unwrap();
    let hash1 = store.put_archive(b"entries of version one").unwrap();
    let hash2 = store.put_archive(b"entries of version two").unwrap();
    let link = |hash: &str| Stored {
        rel: "0008/1.paz".into(),
        sha256: hash.into(),
    };
    store
        .save(false, snap("v1", files("v1"), vec![link(&hash1)]), 2)
        .unwrap();
    store
        .save(false, snap("v2", files("v2"), vec![link(&hash2)]), 3)
        .unwrap();
    store.restore(2, game.path()).unwrap();
    (game, data, store, hash1)
}

/// Rolling back to version 1 brings back its files and returns its archive link.
#[test]
fn rollback_restores_version_n_and_returns_its_links() {
    let (game, _data, store, hash1) = fixture();

    let ops = rollback(game.path(), &store, 1).unwrap();

    assert_eq!(ops.len(), 1);
    assert_eq!(ops[0].target, game.path().join("0008/1.paz"));
    assert_eq!(ops[0].source, store.archive_path(&hash1));
    assert_eq!(
        std::fs::read_to_string(game.path().join("0008/0.pamt")).unwrap(),
        "index v1"
    );
    assert_eq!(
        std::fs::read_to_string(game.path().join("meta/0.papgt")).unwrap(),
        "papgt v1"
    );
    assert_eq!(store.live_state(game.path()).unwrap(), Some(1));
}

/// The base and the version history are still there after the rollback.
#[test]
fn rollback_keeps_the_base_and_the_version_history() {
    let (game, _data, store, _hash1) = fixture();

    rollback(game.path(), &store, 1).unwrap();

    assert!(store.has_base());
    assert_eq!(store.manifest(0).unwrap().label, "base");
    let numbers: Vec<u32> = store.versions().iter().map(|m| m.number).collect();
    assert_eq!(numbers, vec![1, 2]);
    assert_eq!(
        std::fs::read_to_string(store.folder(0).join("files/0008/0.pamt")).unwrap(),
        "index vanilla"
    );
}

/// The base is refused, and a damaged archive stops the rollback before anything is written.
#[test]
fn rollback_refuses_the_base_and_damaged_archives() {
    let (game, _data, store, _hash1) = fixture();
    assert!(rollback(game.path(), &store, 0).is_err());

    let hash_of_v1_link = store.manifest(1).unwrap().links[0].sha256.clone();
    std::fs::write(store.archive_path(&hash_of_v1_link), "rot").unwrap();

    assert!(rollback(game.path(), &store, 1).is_err());
    assert_eq!(
        std::fs::read_to_string(game.path().join("0008/0.pamt")).unwrap(),
        "index v2",
        "nothing written"
    );
}
