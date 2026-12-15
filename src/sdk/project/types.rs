//! The project types: the kinds of mod project, its configuration and the scaffold report.

use std::path::PathBuf;

/// Supported mod project types.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProjectType {
    /// Native Windows DLL / ASI plugin in Rust (cdylib).
    Asi,
    /// Native Windows DLL / ASI plugin in C++ (MinGW).
    AsiCpp,
    /// Format-3 field-name patch document.
    Json,
}

impl ProjectType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Asi => "asi",
            Self::AsiCpp => "cpp",
            Self::Json => "json",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "asi" | "dll" | "native" | "rust" => Some(Self::Asi),
            "cpp" | "c++" | "asi-cpp" | "cplusplus" => Some(Self::AsiCpp),
            "json" | "format3" | "format-3" | "table" => Some(Self::Json),
            _ => None,
        }
    }
}

/// Configuration used to scaffold a new mod project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectConfig {
    pub name: String,
    pub mod_type: ProjectType,
    pub author: String,
    pub version: String,
    pub description: String,
    pub target_dir: PathBuf,
}

/// Report returned after scaffolding a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScaffoldReport {
    pub project_dir: PathBuf,
    pub files_created: Vec<String>,
    pub mod_type: ProjectType,
}
