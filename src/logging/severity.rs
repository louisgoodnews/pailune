//! The severity levels of a log event, ordered from least to most serious.

/// How serious an event is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Info,
    Warn,
    Error,
}

impl Severity {
    /// Severity of a JSON patch note: informational when the patch applied, a warning otherwise.
    pub fn of_patch(ok: bool) -> Self {
        if ok { Self::Info } else { Self::Warn }
    }

    /// Name stored in the database.
    pub fn as_str(self) -> &'static str {
        match self {
            Severity::Info => "info",
            Severity::Warn => "warn",
            Severity::Error => "error",
        }
    }

    /// Severity from its stored name (unknown names read as info).
    pub fn parse(text: &str) -> Self {
        match text {
            "warn" => Severity::Warn,
            "error" => Severity::Error,
            _ => Severity::Info,
        }
    }
}
