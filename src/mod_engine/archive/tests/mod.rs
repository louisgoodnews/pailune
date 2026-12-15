//! Unit tests for the `archive` module.

use std::fs;
use std::path::Path;

use super::*;

/// Detects kinds and unsafe paths.
#[test]
fn detects_kinds_and_unsafe_paths() {
    assert_eq!(kind_of(Path::new("a/Mod.7Z")), Some(ArchiveKind::SevenZip));
    assert_eq!(kind_of(Path::new("m.rar")), Some(ArchiveKind::Rar));
    assert_eq!(kind_of(Path::new("m.asi")), None);
    assert!(is_safe_entry(Path::new("a/./b.txt")));
    assert!(!is_safe_entry(Path::new("../evil")));
    assert!(!is_safe_entry(Path::new("/etc/passwd")));
}

/// Round trips a 7z archive.
#[test]
fn round_trips_a_7z_archive() {
    let tmp = tempfile::tempdir().unwrap();
    let src = tmp.path().join("src");
    fs::create_dir_all(src.join("0036")).unwrap();
    fs::write(src.join("0036/0.paz"), "data").unwrap();
    let archive = tmp.path().join("mod.7z");
    sevenz_rust2::compress_to_path(&src, &archive).unwrap();
    let dest = tmp.path().join("out");
    fs::create_dir_all(&dest).unwrap();
    extract(&archive, ArchiveKind::SevenZip, &dest).unwrap();
    assert_eq!(fs::read_to_string(dest.join("0036/0.paz")).unwrap(), "data");
}

/// Sanitizes restrictive permissions.
#[test]
#[cfg(unix)]
fn sanitizes_restrictive_permissions() {
    use std::os::unix::fs::PermissionsExt;

    let tmp = tempfile::tempdir().unwrap();
    let sub = tmp.path().join("sub");
    fs::create_dir(&sub).unwrap();
    let file = sub.join("test.txt");
    fs::write(&file, "hello").unwrap();
    let exe = sub.join("script.sh");
    fs::write(&exe, "#!/bin/sh").unwrap();

    // Simulate broken permissions from archive headers
    fs::set_permissions(&file, fs::Permissions::from_mode(0o000)).unwrap();
    fs::set_permissions(&exe, fs::Permissions::from_mode(0o555)).unwrap();
    fs::set_permissions(&sub, fs::Permissions::from_mode(0o555)).unwrap();

    sanitize_permissions(tmp.path()).unwrap();

    let sub_mode = fs::symlink_metadata(&sub).unwrap().permissions().mode() & 0o7777;
    let file_mode = fs::symlink_metadata(&file).unwrap().permissions().mode() & 0o7777;
    let exe_mode = fs::symlink_metadata(&exe).unwrap().permissions().mode() & 0o7777;

    // Subdirectory should have user rwx
    assert_eq!(sub_mode & 0o700, 0o700);
    // Regular file should have user rw
    assert_eq!(file_mode & 0o600, 0o600);
    // Executable file should have user rwx (keeps execute)
    assert_eq!(exe_mode & 0o700, 0o700);

    // Verification that directory can be walked and file read
    assert_eq!(fs::read_to_string(&file).unwrap(), "hello");
}

mod rar;
