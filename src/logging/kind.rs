//! The kinds of log event, and the names they are written under.

/// What an event is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EventKind {
    Install,
    Update,
    Remove,
    Deploy,
    Unlink,
    Reset,
    Backup,
    Download,
    Launch,
    Profile,
    Settings,
    Job,
}

/// All kinds with their stored names, used for both directions of mapping.
const KIND_NAMES: [(EventKind, &str); 12] = [
    (EventKind::Install, "install"),
    (EventKind::Update, "update"),
    (EventKind::Remove, "remove"),
    (EventKind::Deploy, "deploy"),
    (EventKind::Unlink, "unlink"),
    (EventKind::Reset, "reset"),
    (EventKind::Backup, "backup"),
    (EventKind::Download, "download"),
    (EventKind::Launch, "launch"),
    (EventKind::Profile, "profile"),
    (EventKind::Settings, "settings"),
    (EventKind::Job, "job"),
];

impl EventKind {
    /// Name stored in the database.
    pub fn as_str(self) -> &'static str {
        KIND_NAMES
            .iter()
            .find(|(k, _)| *k == self)
            .map_or("job", |(_, n)| n)
    }

    /// Kind from its stored name (unknown names read as job).
    pub fn parse(text: &str) -> Self {
        KIND_NAMES
            .iter()
            .find(|(_, n)| *n == text)
            .map_or(EventKind::Job, |(k, _)| *k)
    }
}
