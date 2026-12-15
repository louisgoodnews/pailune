//! The FOMOD installer data types: the config, steps, groups, plugins and conditions.

/// The whole installer.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config {
    pub name: String,
    /// Always installed.
    pub required: Vec<FileInstall>,
    pub steps: Vec<Step>,
    pub conditional: Vec<ConditionalInstall>,
}

/// One wizard page.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Step {
    pub name: String,
    /// Shown only when this holds (flags set by earlier steps).
    pub visible: Option<Condition>,
    pub groups: Vec<Group>,
}

/// How many plugins of a group may be chosen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GroupKind {
    ExactlyOne,
    AtMostOne,
    AtLeastOne,
    All,
    Any,
}

/// A set of options on a page.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub kind: GroupKind,
    pub plugins: Vec<Plugin>,
}

/// How a plugin is offered.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PluginKind {
    Required,
    Recommended,
    Optional,
    CouldBeUsable,
    NotUsable,
}

/// One option.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plugin {
    pub name: String,
    pub description: String,
    /// Image path inside the mod, if any.
    pub image: Option<String>,
    pub files: Vec<FileInstall>,
    /// Flags set when chosen.
    pub flags: Vec<(String, String)>,
    /// Default type, and types that apply when their condition holds.
    pub kind: PluginKind,
    pub kind_rules: Vec<(Condition, PluginKind)>,
}

/// A file or folder to install.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileInstall {
    /// Relative to the mod root (as written in the XML, `\` or `/`).
    pub source: String,
    /// Relative to the game layout; empty means "same as source" for files,
    /// the root for folders.
    pub destination: String,
    pub folder: bool,
    /// Higher wins when two installs write the same file.
    pub priority: i32,
}

/// Files installed when a condition holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConditionalInstall {
    pub condition: Condition,
    pub files: Vec<FileInstall>,
}

/// A dependency expression.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Condition {
    All(Vec<Condition>),
    Any(Vec<Condition>),
    /// Flag has this value (empty value: flag unset or empty).
    Flag(String, String),
    /// A file in the game is `Active`/`Inactive`/`Missing`.
    File(String, String),
    /// Game, script extender or manager versions: treated as met.
    Always,
}
