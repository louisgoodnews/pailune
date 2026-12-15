use super::pa_hash;

/// Vectors from `docs/paz-format.md` §1.1 (verified against the game).
#[test]
fn matches_the_documented_vectors() {
    assert_eq!(pa_hash(b""), 0xDEBA_1DCD);
    assert_eq!(pa_hash(b"gamedata"), 0xAA22_65B1);
    assert_eq!(pa_hash(b"rendererconfigurationmaterial.xml"), 0xAF3D_CEF3);
    assert_eq!(pa_hash(b"paconfig.txt"), 0xA1A8_E934);
    assert_eq!(pa_hash(&[2, 0, 3, 0, 2, 0]), 0xCB19_CCE3);
}
