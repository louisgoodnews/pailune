/// Prints the chain for the local install (`cargo test -- --ignored`); launches nothing.
#[test]
#[ignore = "depends on the local Steam installation"]
fn resolves_the_local_tool_chain() {
    let mut config = crate::config::Config::default();
    config.game.dir = crate::steam::library::find_game(config.game.app_id).expect("game installed");
    let setup = super::setup(&crate::steam::locate::resolve(&config)).expect("proton setup");
    println!("{:#?}", setup.command);
    assert!(
        setup
            .command
            .first()
            .is_some_and(|c| c.ends_with("_v2-entry-point"))
    );
}
