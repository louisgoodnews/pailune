//! Data Browser actions: listing tables from archives, loading table bodies,
//! and inspecting individual records.

mod change;
mod document;
mod field;
mod raw;
mod tables;

use crate::error::Result;
use crate::ui::PailuneApp;
use crate::ui::intent::DataBrowserAction;

impl PailuneApp {
    /// Dispatches Data Browser actions.
    pub(super) fn data_browser_action(
        &mut self,
        action: DataBrowserAction,
    ) -> Result<Option<crate::ui::StatusLine>> {
        match action {
            DataBrowserAction::RefreshTables => {
                self.load_data_browser_tables();
                Ok(None)
            }
            DataBrowserAction::SelectTable(stem) => {
                self.select_data_browser_table(&stem);
                Ok(None)
            }
            DataBrowserAction::SelectRecord(key) => {
                self.select_data_browser_record(key);
                Ok(None)
            }
            DataBrowserAction::SetTargetMod(name) => {
                self.data_browser.target_mod = Some(name);
                Ok(None)
            }
            DataBrowserAction::StartFieldEdit(edit) => {
                self.data_browser.active_edit = Some(edit);
                Ok(None)
            }
            DataBrowserAction::CancelFieldEdit => {
                self.data_browser.active_edit = None;
                Ok(None)
            }
            DataBrowserAction::AddChangeToMod {
                mod_name,
                table_stem,
                record_name,
                record_key,
                field_name,
                new_value,
                is_raw,
                rel_offset,
                original_hex,
            } => {
                self.data_browser.active_edit = None;
                self.add_browser_change_to_mod(
                    &mod_name,
                    &table_stem,
                    &record_name,
                    record_key,
                    field_name.as_deref(),
                    &new_value,
                    is_raw,
                    rel_offset,
                    &original_hex,
                )
            }
        }
    }
}
