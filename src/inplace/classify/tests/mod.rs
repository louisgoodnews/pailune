use super::*;

#[test]
fn classifies_audio_files_as_inplace() {
    assert!(is_inplace_candidate("sound/dialogue/en/hero.wem"));
    assert!(is_inplace_candidate("audio/banks/general.bnk"));
    assert!(is_inplace_candidate("sound/pack01.pck"));
    assert!(is_inplace_candidate("cutscene/dialogue/vo_001.wem"));
}

#[test]
fn classifies_weapon_and_socket_xml_as_inplace() {
    assert!(is_inplace_candidate(
        "gamedata/character/weapon/sword_01.xml"
    ));
    assert!(is_inplace_candidate("gamedata/item/socket/gem_slot.xml"));
}

#[test]
fn excludes_data_tables_from_inplace() {
    assert!(!is_inplace_candidate(
        "gamedata/binarystaticinfo__/bin/iteminfo.pabgb"
    ));
    assert!(!is_inplace_candidate(
        "gamedata/binarystaticinfo__/bin/iteminfo.pabgh"
    ));
    assert!(!is_inplace_candidate("gamedata/sound/table.staticinfobody"));
    assert!(!is_inplace_candidate(
        "gamedata/character/weapon/data.pabgb"
    ));
}

#[test]
fn excludes_regular_ui_and_mesh_files() {
    assert!(!is_inplace_candidate("ui/xml/gamemain/play/view.html"));
    assert!(!is_inplace_candidate("ui/theme.css"));
    assert!(!is_inplace_candidate("character/model.pac"));
    assert!(!is_inplace_candidate("character/texture.dds"));
    assert!(!is_inplace_candidate("ui/dialogue/menu.xml"));
}
