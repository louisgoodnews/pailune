use super::*;

#[test]
fn virtual_paths() {
    let vp = |p: &str| virtual_path(Path::new(p));
    assert_eq!(vp("Mod/files/0012/UI/a.xml").as_deref(), Some("ui/a.xml"));
    assert_eq!(vp("0012/ui/xml/b.html").as_deref(), Some("ui/xml/b.html"));
    assert_eq!(vp("readme.txt"), None);
    assert_eq!(vp("0012"), None);
}
