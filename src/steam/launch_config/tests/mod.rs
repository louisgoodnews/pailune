use super::*;

#[test]
fn launch_options_are_read_and_checked() {
    let root = tempfile::tempdir().unwrap();
    let config = root.path().join("userdata/42/config");
    std::fs::create_dir_all(&config).unwrap();
    let vdf = r#""UserLocalConfigStore" { "Software" { "Valve" { "Steam" { "apps" {
        "3321460" { "LastPlayed" "1" "LaunchOptions" "WINEDLLOVERRIDES=\"winmm=n,b\" %command%" }
        "570" { "LastPlayed" "2" } } } } } }"#;
    std::fs::write(config.join("localconfig.vdf"), vdf).unwrap();
    let roots = [root.path().to_path_buf()];
    let options = steam_launch_options(&roots, 3_321_460).unwrap();
    assert!(enables(&options, "winmm"));
    assert!(!enables(&options, "version"));
    assert_eq!(
        read(&config.join("localconfig.vdf"), 570).as_deref(),
        Some("")
    );
    assert!(enables(
        "WINEDLLOVERRIDES='dxgi,winmm=n' %command%",
        "winmm"
    ));
    assert!(!enables("WINEDLLOVERRIDES=\"winmm=b\" %command%", "winmm"));
    assert!(!enables("%command% -dx12", "winmm"));
}
