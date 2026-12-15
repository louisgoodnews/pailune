//! Deploys interrupted at every journal write must undeploy back to the start.

use super::journal::Dying;
use super::tree::{copy, snapshot};
use crate::db;
use crate::db::links::DbJournal;
use crate::mod_engine::tests::{enabled_registry, fixture};
use crate::mod_engine::{install, plan};
use crate::symlink::{Manifest, deploy, undeploy};
use std::cell::Cell;

/// Stopping a deploy after any journal write, then restarting, always leaves the game revertible.
#[test]
fn interrupted_deploys_are_fully_revertible() {
    // 3 links + 1 created directory are journaled; copies add 3 stamps.
    let linkers: [(deploy::Linker, usize); 2] = [(crate::platform::link_file, 4), (copy, 7)];
    let cases = linkers.into_iter().flat_map(|(linker, writes)| {
        (0..writes + 3).flat_map(move |budget| {
            [
                (linker, writes, budget, false),
                (linker, writes, budget, true),
            ]
        })
    });
    cases.for_each(|(linker, writes, budget, after_write)| {
        let fx = fixture();
        install::import(&fx.sources.join("Cool Mod"), &fx.staging).unwrap();
        install::import(&fx.sources.join("Overlay"), &fx.staging).unwrap();
        let game = fx.config.game.dir.clone();
        let before = snapshot(&game);
        let conn = db::open(&fx.staging.with_file_name("crash.sqlite3")).unwrap();
        let link_plan = plan::build(&fx.config, &fx.staging, &enabled_registry(&fx)).unwrap();
        let mut journal = Dying {
            inner: DbJournal { conn: &conn },
            budget: Cell::new(budget),
            after_write,
        };
        let outcome = deploy::deploy_with(
            &link_plan,
            &[fx.staging.as_path()],
            &mut Manifest::default(),
            &mut journal,
            linker,
        );
        // "Restart": only the persisted manifest survives.
        let mut manifest = db::links::load(&conn).unwrap();
        assert_eq!(
            outcome.is_err(),
            budget < writes,
            "budget {budget} after_write {after_write}"
        );
        let report = undeploy::undeploy(&mut manifest, &mut DbJournal { conn: &conn }).unwrap();
        assert!(
            report.warnings.is_empty(),
            "budget {budget} after_write {after_write}: {:?}",
            report.warnings
        );
        assert_eq!(
            snapshot(&game),
            before,
            "budget {budget} after_write {after_write}"
        );
        assert!(db::links::load(&conn).unwrap().links.is_empty());
    });
}
