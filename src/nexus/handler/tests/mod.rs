//! Unit tests for the `handler` module.

use super::desktop::pick_executable;
use std::fs;
use std::path::PathBuf;

use super::*;

/// Appimages register their own file.
#[test]
fn appimages_register_their_own_file() {
    let dir = tempfile::tempdir().unwrap();
    let image = dir.path().join("Pailune.AppImage");
    fs::write(&image, "").unwrap();
    let mounted = PathBuf::from("/tmp/.mount_x/usr/bin/pailune");
    let picked = pick_executable(Some(image.clone().into()), Ok(mounted.clone()));
    assert_eq!(picked.unwrap(), image);
    let gone = dir.path().join("moved.AppImage");
    let picked = pick_executable(Some(gone.into()), Ok(mounted.clone()));
    assert_eq!(picked.unwrap(), mounted, "a vanished image falls back");
}

/// Exec lines round trip.
#[test]
fn exec_lines_round_trip() {
    let quoted = escape_exec_arg("/opt/My \"Apps\"/100%/pailune");
    assert_eq!(quoted, r#""/opt/My \"Apps\"/100%%/pailune""#);
    let argv = expand_exec(split_exec(&format!("{quoted} %u")), "nxm://x");
    assert_eq!(argv, ["/opt/My \"Apps\"/100%/pailune", "nxm://x"]);
    let mo2 = expand_exec(
        split_exec("env WINEPREFIX=/p wine nxmhandler.exe %u %i"),
        "nxm://y",
    );
    assert_eq!(
        mo2,
        ["env", "WINEPREFIX=/p", "wine", "nxmhandler.exe", "nxm://y"]
    );
}
