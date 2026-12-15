//! Mod management actions: selection, flags, order, import, update, delete.

mod create;
mod files;
mod package;
mod rescan;
mod select;
mod spawn;
mod update;

use crate::error::Result;
use crate::jobs::JobKind;
use crate::mod_engine::registry;
use crate::ui::{Level, ModAction, PailuneApp, StatusLine};

/// Extensions offered in the import dialogs.
const MOD_FILES: [&str; 7] = ["zip", "7z", "rar", "asi", "dll", "json", "ini"];

impl PailuneApp {
    /// Handles mod management actions.
    pub(super) fn mod_action(&mut self, action: ModAction) -> Result<Option<StatusLine>> {
        match action {
            ModAction::Select(name) => self.select(name).map(|()| None),
            ModAction::SetEnabled(name, enabled) => {
                self.update_registry(|r| Ok(registry::with_enabled(r, &name, enabled)))?;
                Ok(Some(changed()))
            }
            ModAction::SetAll(enabled) => {
                self.update_registry(|r| Ok(registry::with_all(r, enabled)))?;
                Ok(Some(changed()))
            }
            ModAction::Move(name, to) => {
                self.update_registry(|r| Ok(registry::moved(r, &name, to)))?;
                Ok(Some(changed()))
            }
            ModAction::Delete(name) => {
                self.confirm = None;
                self.submit(JobKind::Remove(name.clone()));
                Ok(Some(StatusLine::new(
                    Level::Info,
                    format!("Deleting '{name}'…"),
                )))
            }
            ModAction::Update(name) => self.update_mod(name).map(Some),
            ModAction::OpenFolder(name) => self
                .open_path(&self.paths.staging.join(name))
                .map(|()| None),
            ModAction::ShowReadme(rel) => self.show_readme(rel).map(|()| None),
            ModAction::CloseReadme => {
                self.mods.readme = None;
                Ok(None)
            }
            ModAction::CreateModPrompt => {
                self.mods.create_mod = Some(crate::ui::state::CreateModDraft::default());
                Ok(None)
            }
            ModAction::CloseCreateMod => {
                self.mods.create_mod = None;
                Ok(None)
            }
            ModAction::CreateMod {
                name,
                author,
                version,
                description,
            } => self.create_mod(name, author, version, description),
            ModAction::PackageModPrompt(name) => self.package_prompt(name),
            ModAction::ClosePackageMod => {
                self.mods.package_mod = None;
                Ok(None)
            }
            ModAction::PackageMod(meta) => self.package_mod(meta),
            ModAction::SpawnProjectPrompt => {
                self.mods.spawn_project = Some(crate::ui::state::SpawnProjectDraft::default());
                Ok(None)
            }
            ModAction::CloseSpawnProject => {
                self.mods.spawn_project = None;
                Ok(None)
            }
            ModAction::SpawnProject(draft) => self.spawn_project(draft),
            ModAction::ImportFolder => Ok(Some(
                self.import(rfd::FileDialog::new().pick_folder().into_iter().collect()),
            )),
            ModAction::ImportFiles => Ok(Some(
                self.import(
                    rfd::FileDialog::new()
                        .add_filter("Mods", &MOD_FILES)
                        .pick_files()
                        .unwrap_or_default(),
                ),
            )),
            ModAction::ImportPaths(paths) => Ok(Some(self.import(paths))),
            ModAction::SaveModFile(path, text) => self.save_mod_file(path, text),
            ModAction::RestoreDeleted(id) => {
                self.mods.undo = None;
                self.submit(JobKind::RestoreDeleted(id));
                Ok(Some(StatusLine::new(Level::Info, "Restoring…")))
            }
            ModAction::PurgeDeleted(id) => {
                self.submit(JobKind::PurgeDeleted(id));
                Ok(None)
            }
            ModAction::SetVariant(name, variant) => self.set_variant(name, variant),
            ModAction::Rescan => self.rescan(),
        }
    }
}

/// Status after a change to the mod list.
fn changed() -> StatusLine {
    StatusLine::new(Level::Info, "Selection changed — press Apply to deploy")
}
