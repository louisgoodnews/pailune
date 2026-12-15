/// Several threads opening a fresh database at once must all succeed.
#[test]
fn concurrent_first_open() {
    (0..20).for_each(|_| {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("x.sqlite3");
        let handles: Vec<_> = (0..6)
            .map(|_| {
                let path = path.clone();
                std::thread::spawn(move || super::open(&path).map(drop).map_err(|e| e.to_string()))
            })
            .collect();
        let errors: Vec<_> = handles
            .into_iter()
            .filter_map(|h| h.join().unwrap().err())
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
    });
}

mod storage;

mod manifest;
pub(crate) use manifest::save;
