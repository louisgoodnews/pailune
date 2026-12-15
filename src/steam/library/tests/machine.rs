/// Run with `cargo test -- --ignored` on a machine with the game installed.
#[test]
#[ignore = "depends on the local Steam installation"]
fn detects_the_installed_game() {
    let found = super::find_game(crate::config::CRIMSON_DESERT_APP_ID);
    println!("detected: {found:?}");
    assert!(found.is_some_and(|dir| dir.join("bin64/CrimsonDesert.exe").is_file()));
}
