use super::*;

#[test]
fn progress_follows_the_facts() {
    let mut facts = Facts {
        game_ready: true,
        ..Facts::default()
    };
    assert_eq!(
        (facts.completed(), facts.current()),
        (1, Some(Step::AddMod))
    );
    facts.has_mods = true;
    facts.has_enabled = true;
    facts.applied = true;
    facts.played = true;
    assert_eq!((facts.completed(), facts.current()), (5, None));
}
