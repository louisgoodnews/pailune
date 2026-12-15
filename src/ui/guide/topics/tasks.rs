//! Guide topics for everyday mod and profile tasks.

use super::Topic;

/// Guide topics for everyday mod and profile tasks.
pub(super) const TASKS: &[Topic] = &[
    Topic {
        title: "Install a mod from a file",
        keywords: "import zip 7z rar folder archive drag drop add",
        body: &[
            "Mods tab › Import archives / files… (Ctrl+I) or Import folder…, or drop files onto the window.",
            "Supported: folders, .zip, .7z, .rar, and loose .asi, .dll or .json files.",
            "The mod is copied into Pailune's staging folder; your download is not changed.",
        ],
    },
    Topic {
        title: "Install mods from Nexus Mods",
        keywords: "nexus download api key nxm mod manager button browser",
        body: &[
            "Nexus tab › paste your personal API key (nexusmods.com › your account › API keys) › Save key.",
            "Press \"Make Pailune the nxm:// handler\" once; then the website's \"Mod manager download\" button sends files to Pailune.",
            "Each download asks for confirmation before it starts.",
        ],
    },
    Topic {
        title: "Install a collection",
        keywords: "collection modlist list curator revision",
        body: &[
            "Nexus tab › Collections › paste the collection's address or slug › Fetch.",
            "Review the members, untick optional ones, then Install. Mods are ordered like the curator's list.",
            "Premium accounts download everything at once; free accounts click each member's link on the website and Pailune accepts the matching downloads.",
        ],
    },
    Topic {
        title: "Enable, disable and order mods",
        keywords: "load order priority checkbox move up down enable disable win",
        body: &[
            "Tick a mod's checkbox to enable it; untick to disable. Nothing reaches the game until Apply.",
            "Mods lower in the list win when two change the same file. Use the arrows in the details panel to move a mod, or type its new number into \"Move to number\".",
        ],
    },
    Topic {
        title: "Apply, Unlink and what happens to game files",
        keywords: "apply deploy symlink unlink bak original safe",
        body: &[
            "Apply links enabled mods into the game folder. A replaced original is renamed to .bak.",
            "Unlink all removes every link and restores the .bak originals, leaving the game as it was.",
            "Mods inside the game's archives are packed into Pailune's own archive group; the game's archives are never edited.",
        ],
    },
    Topic {
        title: "Choose an option of a mod",
        keywords: "variant option choice fomod folder json multiplier alternative",
        body: &[
            "Some mods ship several versions in separate folders. Select the mod; the details panel offers a choice.",
            "Only the chosen option is deployed. Press Apply after changing it.",
            "Mods with a FOMOD installer show its pages in the details panel; the recommended choices are used until you change them.",
            "JSON mods with one file per choice (e.g. 2x, 5x, 10x) offer those files as options; only the chosen file is applied.",
        ],
    },
    Topic {
        title: "Change the values of a JSON mod",
        keywords: "json patch edit value number bytes stack field",
        body: &[
            "Select the mod: its JSON files appear under “JSON patches” in the details panel.",
            "Each change shows the original value and the new one. Type a new number (or bytes as hex); “Raw JSON” edits the whole file.",
            "Save, then press Apply. The original bytes are still checked first, so a wrong guess changes nothing.",
        ],
    },
    Topic {
        title: "Find out why a mod has no effect",
        keywords: "conflict overwrite lose win not working",
        body: &[
            "A ⚔ badge shows how many files a mod wins and loses against others.",
            "Select the mod and open its conflict list: files it loses are replaced by a mod lower in the list. Move it further down to make it win.",
            "JSON mods conflict only where they change the same values; the list names the records (e.g. Arrow). The lower mod's values win.",
            "Check the Log tab for messages about this mod.",
        ],
    },
    Topic {
        title: "Update mods",
        keywords: "update new version check newer",
        body: &[
            "Nexus tab › Check updates. Mods with a newer file are marked.",
            "Select a mod › Update: Nexus mods show their file list, other mods ask for a replacement archive.",
            "Settings › Behavior can check for updates every time Pailune starts.",
        ],
    },
    Topic {
        title: "Undo a delete",
        keywords: "undo deleted trash restore recover removed",
        body: &[
            "Press Undo in the status bar right after deleting, or open \"Recently deleted\" below the mod list.",
            "How many deleted mods are kept is set in Settings › Mods.",
        ],
    },
    Topic {
        title: "Switch between mod setups",
        keywords: "profile setup preset save load launch options",
        body: &[
            "Profiles tab › type a name › Save current as stores which mods are enabled and their order.",
            "Load switches to a profile; press Apply afterwards. Each profile can have its own launch options.",
        ],
    },
];
