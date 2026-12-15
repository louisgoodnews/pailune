//! Data Browser page state: the table list, the selected record and the open field edit.

/// Data Browser page state.
#[derive(Debug, Clone, Default)]
pub struct DataBrowserState {
    pub tables: Vec<crate::tables::browser::TableSummary>,
    pub table_filter: String,
    pub selected_table: Option<String>,
    pub record_filter: String,
    pub records: Vec<crate::tables::Record>,
    pub body: Vec<u8>,
    pub selected_record: Option<u64>,
    pub inspected: Option<crate::tables::browser::InspectedRecord>,
    pub error: Option<String>,
    pub loaded: bool,
    /// Destination mod for injecting edits from the browser.
    pub target_mod: Option<String>,
    /// Field edit draft currently open in the inspector.
    pub active_edit: Option<ActiveFieldEdit>,
}

/// An edit draft being prepared in the Data Browser inspector.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveFieldEdit {
    pub field_name: String,
    pub field_type: String,
    pub original_value: String,
    pub new_value: String,
    pub is_raw: bool,
    pub rel_offset: usize,
    pub original_hex: String,
}
