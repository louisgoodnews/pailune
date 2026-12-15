//! Intents of the visual mod creator and of the Data Browser.

/// Visual mod creator intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CreatorAction {
    ApplyGraph,
    ExportZip,
    LoadTemplate(String),
    ClearGraph,
    DeleteNode(String),
}

/// Game data browser intents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DataBrowserAction {
    SelectTable(String),
    SelectRecord(u64),
    RefreshTables,
    SetTargetMod(String),
    StartFieldEdit(crate::ui::state::ActiveFieldEdit),
    CancelFieldEdit,
    AddChangeToMod {
        mod_name: String,
        table_stem: String,
        record_name: String,
        record_key: u64,
        field_name: Option<String>,
        new_value: String,
        is_raw: bool,
        rel_offset: usize,
        original_hex: String,
    },
}
