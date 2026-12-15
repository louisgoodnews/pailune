#[test]
fn draws_a_crescent() {
    let icon = super::icon();
    assert_eq!(icon.rgba.len(), 64 * 64 * 4);
    let accent = icon.rgba.chunks(4).filter(|p| p == &super::ACCENT).count();
    assert!((300..1200).contains(&accent), "{accent} crescent pixels");
}
