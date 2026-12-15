use super::*;

#[test]
#[cfg(unix)]
fn key_file_is_private_even_over_a_loose_file() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("nexus_api_key");
    fs::write(&path, "old").unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
    save(&path, " secret ").unwrap();
    assert_eq!(
        fs::metadata(&path).unwrap().permissions().mode() & 0o777,
        0o600
    );
    assert_eq!(load(&path).as_deref(), Some("secret"));
    save(&path, "").unwrap();
    assert_eq!(load(&path), None);
}
