//! Unit tests for the `run` module.

use crate::launch::run::routes::{launch_url, run_url};

use super::*;

/// Matches proton cmdlines.
#[test]
fn matches_proton_cmdlines() {
    let names = |argv0: &[u8]| crate::platform::names_program(argv0, GAME_PROCESS);
    assert!(names(
        b"Z:\\games\\Crimson Desert\\bin64\\CrimsonDesert.exe"
    ));
    assert!(!names(b"/usr/bin/steam"));
    assert_eq!(launch_url(3_321_460), "steam://rungameid/3321460");
    assert!(names(b"C:\\Games\\crimsondesert.EXE"));
    assert!(!names(b"/usr/bin/kate"));
    assert_eq!(
        run_url(1, &["-dx12".into(), "a b".into()]),
        "steam://run/1//-dx12%20a%20b/"
    );
}
