//! Finds one encrypted XML entry of the installed game (read only).

use crate::paz::{Encryption, extract, pamt};
use std::fs;
use std::path::Path;

/// The first encrypted entry under 200 KB that decrypts to XML, as
/// `(group, vpath, data)`. Current index names carry no extension (paz-format
/// §5.2.1) and the ChaCha20 key depends on the name, so each candidate is
/// tried as `stem.xml` and kept only when its decrypted bytes start with `<`.
pub fn encrypted_xml(game: &Path, groups: &[String]) -> (String, String, Vec<u8>) {
    groups
        .iter()
        .find_map(|group| {
            let dir = game.join(group);
            let index = pamt::parse(group, &fs::read(dir.join("0.pamt")).unwrap()).unwrap();
            index
                .files
                .iter()
                .filter(|(p, r)| {
                    p.ends_with(".xml")
                        && Encryption::from_flags(r.flags) == Encryption::ChaCha20
                        && r.orig_size < 200_000
                })
                .find_map(|(p, r)| {
                    let vpath = format!("{}.xml", p.rsplit_once(".#")?.0);
                    let data = extract::extract(&dir, &vpath, r).ok()?;
                    is_xml(&data).then_some((group.clone(), vpath, data))
                })
        })
        .expect("an encrypted xml exists")
}

/// Valid UTF-8 that opens with a tag (`<name`, `<?` or `<!`). A wrong key
/// produces binary that can start with `<` by chance, so the first byte alone
/// is not enough.
fn is_xml(data: &[u8]) -> bool {
    std::str::from_utf8(data).is_ok_and(|text| {
        let body = text.trim_start_matches('\u{feff}').trim_start();
        body.strip_prefix('<')
            .and_then(|rest| rest.chars().next())
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '?' || c == '!')
    })
}
