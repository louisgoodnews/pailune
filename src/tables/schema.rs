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

impl Table {
    /// Whether `field` is one of this table's top-level fields and no other
    /// top-level field has its shape, so the shape alone names it.
    pub fn has_unique_shape(&self, field: &Field) -> bool {
        self.fields.iter().any(|f| std::ptr::eq(f, field))
            && self
                .fields
                .iter()
                .filter(|f| f.shape == field.shape)
                .count()
                == 1
    }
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
    /// Whether mods may change this field by name. A `list:*` field needs a
    /// certain name, or a shape that is unique in its table (`unique_shape`,
    /// see [`Table::has_unique_shape`]).
    pub fn editable(&self, unique_shape: bool) -> bool {
        (self.offset == "proven" && self.name_certain && self.shape.starts_with("fixed:"))
            || (self.shape.starts_with("list")
                && (self.offset == "proven" || self.offset == "inferred")
                && (self.name_certain || unique_shape))
            || self.shape == "struct"
    }
}
