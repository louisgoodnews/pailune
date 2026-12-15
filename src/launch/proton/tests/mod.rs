use super::*;

#[test]
fn chains_proton_into_the_runtime() {
    let tmp = tempfile::tempdir().unwrap();
    let (proton, slr) = (tmp.path().join("Proton"), tmp.path().join("SLR"));
    fs::create_dir_all(&proton).unwrap();
    fs::create_dir_all(&slr).unwrap();
    fs::write(
        proton.join("toolmanifest.vdf"),
        r#""manifest" { "commandline" "/proton %verb%" "require_tool_appid" "4183110" }"#,
    )
    .unwrap();
    fs::write(
        slr.join("toolmanifest.vdf"),
        r#""manifest" { "commandline" "/_v2-entry-point --verb=%verb% --" }"#,
    )
    .unwrap();
    let find = |id: u32| (id == 4_183_110).then(|| slr.clone());
    let chain = tool_chain(&proton, &find, 3);
    let expected = [
        format!("{}/_v2-entry-point", slr.display()),
        "--verb=waitforexitandrun".into(),
        "--".into(),
        format!("{}/proton", proton.display()),
        "waitforexitandrun".into(),
    ];
    assert_eq!(chain, expected);
}

mod machine;
