use super::*;

#[test]
fn parses_full_and_bare_links() {
    let link = parse("nxm://CrimsonDesert/mods/12/files/345?key=abc&expires=99&user_id=1").unwrap();
    assert_eq!(
        (link.domain.as_str(), link.mod_id, link.file_id),
        ("crimsondesert", 12, 345)
    );
    assert_eq!((link.key.as_deref(), link.expires), (Some("abc"), Some(99)));
    let bare = parse("nxm://crimsondesert/mods/1/files/2").unwrap();
    assert_eq!((bare.key.as_deref(), bare.expires), (None, None));
    assert!(parse("nxm://crimsondesert/mods/x/files/2").is_err());
    assert!(parse("https://nexusmods.com").is_err());
    assert!(validate(&link, "crimsondesert").is_ok());
    assert!(
        validate(&bare, "crimsondesert").is_err(),
        "no key, no download"
    );
    assert!(validate(&link, "skyrim").is_err());
    let err = parse("nxm://x/mods/a/files/1?key=SECRET")
        .unwrap_err()
        .to_string();
    assert!(!err.contains("SECRET"));
}

#[test]
fn mod_ids_from_urls() {
    assert_eq!(parse_mod_id(" 42 ").unwrap(), 42);
    assert_eq!(
        parse_mod_id("https://www.nexusmods.com/crimsondesert/mods/77?tab=files").unwrap(),
        77
    );
    assert!(parse_mod_id("abc").is_err());
}
