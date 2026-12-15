//! The layout types of a game table: the layout file, a table and a field.

use serde::Deserialize;
use std::collections::BTreeMap;

/// The layout file.
#[derive(Debug, Deserialize)]
pub struct Layouts {
    pub game_version: String,
    pub tables: BTreeMap<String, Table>,
}

/// One table's layout.
#[derive(Debug, Clone, Deserialize)]
pub struct Table {
    pub class: String,
    pub key_size: usize,
    pub records: usize,
    /// Only the leading fields are known; the rest of each record is left
    /// as it is.
    #[serde(default)]
    pub partial: bool,
    pub fields: Vec<Field>,
}

/// One field of a record payload (the key and name come before it).
#[derive(Debug, Clone, Deserialize)]
pub struct Field {
    pub name: String,
    /// `fixed:N`, `str`, `loc`, `list:N`, `list:str`, `list:loc`, `struct`, `list:struct`.
    pub shape: String,
    /// `bool`, `int`, `float`, `ref`, `hash`, `vec3` or `raw`.
    pub meaning: String,
    /// `proven` or `inferred`.
    pub offset: String,
    pub name_certain: bool,
    #[serde(default)]
    pub subfields: Vec<Field>,
}

impl Field {
    /// Whether mods may change this field by name.
    pub fn editable(&self) -> bool {
        (self.offset == "proven" && self.name_certain && self.shape.starts_with("fixed:"))
            || (self.shape.starts_with("list")
                && (self.offset == "proven" || self.offset == "inferred"))
            || self.shape == "struct"
    }
}
