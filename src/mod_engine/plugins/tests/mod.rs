use super::*;
use std::fs;

#[test]
fn finds_plugins_owners_and_settings() {
    let dir = tempfile::tempdir().unwrap();
    let (bin64, staging) = (dir.path().join("bin64"), dir.path().join("staging"));
    fs::create_dir_all(bin64.join("scripts")).unwrap();
    fs::create_dir_all(staging.join("Skip/bin64")).unwrap();
    fs::write(staging.join("Skip/bin64/skip.asi"), "").unwrap();
    fs::write(staging.join("Skip/bin64/skip.ini"), "[Main]\nSpeed=2\n").unwrap();
    fs::write(bin64.join("skip.asi"), "").unwrap();
    fs::write(bin64.join("skip.ini"), "").unwrap();
    fs::write(bin64.join("scripts/Other.ASI"), "").unwrap();
    let links = [LinkRecord {
        target: bin64.join("skip.asi"),
        source: staging.join("Skip/bin64/skip.asi"),
        backup: None,
        stamp: None,
    }];
    let plugins = scan(&bin64, &links, &staging);
    let summary: Vec<_> = plugins
        .iter()
        .map(|p| (p.name.as_str(), p.owner.as_deref(), p.ini.is_some()))
        .collect();
    assert_eq!(
        summary,
        [
            ("scripts/Other.ASI", None, false),
            ("skip.asi", Some("Skip"), true)
        ]
    );
}

mod e2e;
