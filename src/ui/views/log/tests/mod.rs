#[test]
fn formats_timestamps() {
    assert_eq!(super::timestamp(0), "1970-01-01 00:00:00");
    assert_eq!(super::timestamp(1_792_113_598), "2026-10-16 01:19:58");
}
