use crate::paz::hash::pa_hash;

/// The 24 bytes before the checksum of the build 2.7.1 layout: four u16
/// words, a zero u16, a length-prefixed name, then a u32 offset of that name.
/// Synthetic bytes, shaped like the installed file.
fn current_body() -> Vec<u8> {
    let mut body = vec![2, 0, 7, 0, 1, 0, 1, 0, 0, 0, 6, 0, 0, 0];
    body.extend(b"dlc_01");
    body.extend(14u32.to_le_bytes());
    body
}

/// The body with its `pa_hash` appended.
fn with_checksum(mut body: Vec<u8>) -> Vec<u8> {
    body.extend(pa_hash(&body).to_le_bytes());
    body
}

#[test]
fn parses_version_2_3_2() {
    let data = [2, 0, 3, 0, 2, 0, 0xE3, 0xCC, 0x19, 0xCB];
    let v = super::parse(&data).unwrap();
    assert_eq!(v.to_string(), "2.3.2");
    assert!(super::parse(&[2, 0, 3, 0, 2, 0, 0, 0, 0, 0]).is_err());
}

#[test]
fn parses_the_28_byte_layout() {
    let data = with_checksum(current_body());
    assert_eq!(data.len(), 28);
    assert_eq!(super::parse(&data).unwrap().to_string(), "2.7.1");
}

#[test]
fn rejects_a_changed_opaque_byte_or_a_short_file() {
    let mut data = with_checksum(current_body());
    data[10] ^= 1;
    assert!(super::parse(&data).is_err());
    assert!(super::parse(&[2, 0, 7, 0, 1]).is_err());
}
