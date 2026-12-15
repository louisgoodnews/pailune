//! State transitions triggered by [`Action`]s, grouped by feature.

mod backups;
mod collections;
mod creator;
mod data_browser;
mod deploy;
mod environment;
mod guide;
mod modlist;
mod mods;
mod nexus;
mod poll;
mod profiles;
mod queue;
mod reload;
mod save_edit;
mod shared;

pub use save_edit::changes as save_changes;
mod settings;

use super::{Action, Confirm, Level, PailuneApp, StatusLine};
use crate::error::Result;

impl StatusLine {
    /// A status line with the given severity.
    pub fn new(level: Level, text: impl Into<String>) -> Self {
        Self {
            level,
            text: text.into(),
        }
    }
}

impl PailuneApp {
    /// Applies one action and records its outcome in the status bar.
    pub fn dispatch(&mut self, action: Action) {
        let outcome: Result<Option<StatusLine>> = match action {
            Action::Mod(action) => self.mod_action(action),
            Action::Deploy(action) => self.deploy_action(action),
            Action::Profile(action) => self.profile_action(action).map(Some),
            Action::Nexus(action) => self.nexus_action(action),
            Action::Setup(action) => self.setup_action(action),
            Action::Backup(action) => self.backup_action(action),
            Action::Guide(action) => self.guide_action(action),
            Action::Notice(action) => self.notice_action(action),
            Action::ModList(action) => self.modlist_action(action),
            Action::DataBrowser(action) => self.data_browser_action(action),
            Action::Creator(action) => self.creator_action(action),
            Action::SwitchTab(tab) => {
                self.tab = tab;
                // The game writes saves while Pailune runs: read them fresh.
                let fresh = match tab {
                    super::Tab::Saves => self.reload(),
                    super::Tab::DataBrowser if !self.data_browser.loaded => {
                        self.load_data_browser_tables();
                        Ok(())
                    }
                    _ => Ok(()),
                };
                fresh.and_then(|()| self.refresh_log()).map(|()| None)
            }
            Action::BrowseGameDir => Ok(Some(self.browse_game_dir())),
            Action::SaveSettings => self.save_settings().map(Some),
            Action::RefreshLog => self.refresh_log().map(|()| None),
            Action::OpenLogFolder => self.open_path(&self.paths.logs.clone()).map(|()| None),
            Action::CopyLog => {
                let count = self.log.events.len();
                self.window.clipboard = Some(crate::logging::as_text(&self.log.events));
                Ok(Some(StatusLine::new(
                    Level::Success,
                    format!("Copied {count} log entries to the clipboard"),
                )))
            }
            Action::Copy(text) => {
                self.window.clipboard = Some(text);
                Ok(Some(StatusLine::new(
                    Level::Success,
                    "Copied to the clipboard",
                )))
            }
            Action::Quit => {
                self.window.quit = true;
                Ok(None)
            }
            // Deletes are undoable, so they ask only when the user wants it (R-04).
            Action::Ask(Confirm::DeleteMod(name)) if !self.config.behavior.confirm_deletes => {
                self.mod_action(super::ModAction::Delete(name))
            }
            Action::Ask(confirm) => Ok(self.ask(Some(confirm))),
            Action::Dismiss => Ok(self.ask(None)),
        };
        match outcome {
            Ok(Some(line)) => self.status = line,
            Ok(None) => {}
            Err(err) => self.status = StatusLine::new(Level::Error, err.to_string()),
        }
        self.refresh_environment();
    }

    /// Opens (`Some`) or closes (`None`) a confirmation dialog.
    fn ask(&mut self, confirm: Option<Confirm>) -> Option<StatusLine> {
        self.confirm = confirm;
        None
    }
}
