use super::*;

#[test]
fn parses_env_command_and_args() {
    let spec = parse(r#"WINEDLLOVERRIDES="winmm=n,b" DXVK_HUD=1 %command% -dx12 "--name=a b""#);
    assert_eq!(
        spec.env,
        [
            ("WINEDLLOVERRIDES".into(), "winmm=n,b".into()),
            ("DXVK_HUD".into(), "1".into())
        ]
    );
    assert_eq!(spec.args, ["-dx12", "--name=a b"]);
    let wrapped = parse("PROTON_LOG=1 gamemoderun mangohud %command% -windowed");
    assert_eq!(wrapped.wrapper, ["gamemoderun", "mangohud"]);
    assert_eq!(wrapped.args, ["-windowed"]);
    assert_eq!(parse("-windowed").args, ["-windowed"]);
    assert_eq!(parse("   "), LaunchSpec::default());
}
