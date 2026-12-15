#[test]
fn parses_version_2_3_2() {
    let data = [2, 0, 3, 0, 2, 0, 0xE3, 0xCC, 0x19, 0xCB];
    let v = super::parse(&data).unwrap();
    assert_eq!(v.to_string(), "2.3.2");
    assert!(super::parse(&[2, 0, 3, 0, 2, 0, 0, 0, 0, 0]).is_err());
}
