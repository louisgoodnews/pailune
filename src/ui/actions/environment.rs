//! Re-probing the game folder, the loader and the backup state after an action.

use crate::backup::snapshot;
use crate::db;
use crate::steam::locate;
use crate::ui::PailuneApp;

impl PailuneApp {
    /// Re-probes the game directory, loader and backup state.
    pub fn refresh_environment(&mut self) {
        self.info = locate::resolve(&self.config);
        self.game = locate::game_status(&self.info);
        self.loader = locate::detect_loader(&self.info);
        self.loader_off = locate::loader_disabled(self.loader, self.config.game.app_id);
        let manifest = db::links::load(&self.conn).unwrap_or_default();
        self.deployed_links = manifest.links.len();
        self.dirty =
            db::mods::pending(&self.conn, &self.registry, self.deployed_links).unwrap_or(true);
        self.backup = snapshot::status(&self.info, &manifest);
        self.archives = crate::paz::status::inspect(&self.info.game_dir);
        self.inplace_versions = crate::inplace::Store {
            root: self.paths.game_backup.clone(),
        }
        .versions();
        self.plugins = crate::mod_engine::plugins::scan(
            &self.info.bin64_dir,
            &manifest.links,
            &self.paths.staging,
        );
    }
}
