use super::*;

#[test]
fn validates_and_resets() {
    let mut draft = SettingsDraft::from_config(&Config::default());
    assert!(draft.to_config().is_err(), "no game folder yet");
    draft.game_dir = "/games/cd".into();
    draft.config.nexus.domain = " CrimsonDesert ".into();
    assert_eq!(draft.to_config().unwrap().nexus.domain, "crimsondesert");
    draft.config.logging.level = "pailune=nonsense=x".into();
    assert!(draft.to_config().is_err());
    draft = draft.reset(SettingsPage::Advanced);
    draft.config.mods.trash_keep = 3;
    draft = draft.reset(SettingsPage::Mods);
    assert_eq!(draft.config.mods, Default::default());
    assert!(draft.to_config().is_ok());
}
