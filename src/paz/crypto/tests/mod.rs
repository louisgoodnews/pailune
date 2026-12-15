use super::*;

/// Example from lazorr410's notes, quoted in the spec.
#[test]
fn derives_the_documented_key() {
    let seed = seed("ui/rendererconfigurationmaterial.xml");
    assert_eq!(seed, 0xAF3D_CEF3);
    // The spec lists the key as a byte dump.
    let expected = "90ac5ccf9aa656c59ca050c396aa5ac99ea252c19aa656c596aa5ac992ae5ecd";
    let hex: String = key(seed).iter().map(|b| format!("{b:02x}")).collect();
    assert_eq!(hex, expected);
    let mut data = b"round trip".to_vec();
    apply("a/b.xml", &mut data).unwrap();
    apply("a/b.xml", &mut data).unwrap();
    assert_eq!(data, b"round trip");
}
