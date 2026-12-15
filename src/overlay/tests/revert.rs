//! The overlay is applied and reverted, and the game files come back exactly.

use super::game_lookup;
use super::sources::write_mod_files;
use super::vanilla::vanilla_game;
use crate::config::paths::DataPaths;
use crate::db;
use crate::jobs::pool::JobPool;
use crate::jobs::tests::wait_all;
use crate::jobs::{JobKind, tasks};
use crate::mod_engine::registry;
use crate::mod_engine::tests::fixture;
use crate::paz::papgt;
use crate::paz::pathc;
use crate::symlink::{PathState, path_state};
use std::fs;
use std::sync::Arc;

/// Applying an overlay overrides game files, and unlinking restores them exactly.
#[test]
fn overlay_overrides_game_files_and_reverts_exactly() {
    let fx = fixture();
    let game = fx.config.game.dir.clone();
    let (vanilla_papgt, vanilla_pathc, vanilla_paz) = vanilla_game(&game);
    write_mod_files(&fx);

    let root = fx.staging.parent().unwrap().to_path_buf();
    let paths = DataPaths::under(&root, &root);
    paths.create_dirs().unwrap();
    let pool = JobPool::spawn(2, paths.clone(), Arc::new(tasks::run), Arc::new(|| {}));
    let imports: Vec<_> = ["Radial", "Prebuilt"]
        .iter()
        .map(|m| {
            pool.submit(
                JobKind::Import {
                    source: fx.sources.join(m),
                    replace: None,
                },
                &fx.config,
            )
        })
        .collect();
    assert!(wait_all(&pool, &imports).iter().all(Result::is_ok));
    let mut conn = db::open(&paths.database).unwrap();
    db::mods::update(&mut conn, |r| Ok(registry::with_all(r, true))).unwrap();
    let apply = pool.submit(JobKind::Apply, &fx.config);
    let message = wait_all(&pool, &[apply]).remove(0).unwrap();
    println!("{message:?}");

    let table = papgt::parse(&fs::read(game.join("meta/0.papgt")).unwrap()).unwrap();
    let names: Vec<_> = table.groups.iter().map(|g| g.name.as_str()).collect();
    assert_eq!(
        names,
        ["0100", "0101", "0000", "0036"],
        "overlays registered first"
    );
    assert!(matches!(
        path_state(&game.join("0100")),
        PathState::Symlink(_)
    ));
    assert_eq!(
        game_lookup(&game, "ui/title.html").as_deref(),
        Some("<html>modded</html>")
    );
    assert_eq!(
        game_lookup(&game, "ui/menu.css").as_deref(),
        Some("a{color:red}")
    );
    assert_eq!(game_lookup(&game, "ui/new.xml").as_deref(), Some("<new/>"));
    let icon = game_lookup(&game, "ui/icon.dds").expect("texture packed");
    assert!(
        icon.as_bytes()[128..].iter().all(|b| *b == 0x55),
        "modded texture served"
    );
    let live_pathc = pathc::parse(&fs::read(game.join("meta/0.pathc")).unwrap()).unwrap();
    assert_eq!(
        live_pathc.lookup("ui/icon.dds").map(|(_, m)| m),
        Some([128, 32, 16, 0])
    );
    let fresh = game_lookup(&game, "ui/brandnew.dds").expect("new texture packed");
    assert!(fresh.as_bytes()[128..].iter().all(|b| *b == 0x77));
    assert_eq!(
        live_pathc.lookup("ui/brandnew.dds").map(|(_, m)| m),
        Some([128, 32, 16, 0]),
        "new texture registered in PATHC"
    );
    assert_eq!(
        game_lookup(&game, "ui/broken.dds"),
        None,
        "invalid textures are skipped"
    );
    assert_eq!(
        fs::read(game.join("0000/0.paz")).unwrap(),
        vanilla_paz,
        "vanilla archives untouched"
    );

    let unlink = pool.submit(JobKind::UnlinkAll, &fx.config);
    assert!(wait_all(&pool, &[unlink])[0].is_ok());
    assert_eq!(fs::read(game.join("meta/0.papgt")).unwrap(), vanilla_papgt);
    assert_eq!(fs::read(game.join("meta/0.pathc")).unwrap(), vanilla_pathc);
    assert!(!game.join("0100").exists() && !game.join("0101").exists());
    assert_eq!(
        game_lookup(&game, "ui/title.html").as_deref(),
        Some("<html>vanilla</html>")
    );
}
