use super::*;

#[test]
fn partial_storage_is_for_textures_only() {
    assert_eq!(storage_flags("ui/a.dds", 0x0001), 0x0001);
    assert_eq!(storage_flags("character/model/x.pac", 0x0001), 0x0000);
    assert_eq!(storage_flags("character/model/x.pac", 0x0031), 0x0030);
    assert_eq!(storage_flags("ui/a.xml", 0x0032), 0x0032);
    assert_eq!(
        storage_flags("gamedata/bin/x.staticinfoheader", 0x0002),
        0x0000
    );
    assert_eq!(
        storage_flags("gamedata/bin/x.staticinfobody", 0x0032),
        0x0032
    );
}
