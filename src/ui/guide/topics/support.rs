//! Guide topics on sharing, backups, saves, updates and troubleshooting.

use super::Topic;

/// Guide topics on sharing, backups, saves, updates and troubleshooting.
pub(super) const SUPPORT: &[Topic] = &[
    Topic {
        title: "Share or move my whole setup",
        keywords: "mod list export import share copy another computer reinstall missing",
        body: &[
            "Profiles › Export mod list… saves the order, enabled mods, options and Nexus origins to a file.",
            "Import mod list… applies it: installed mods are ordered as listed; missing ones are listed with ways to get them and take their place once installed.",
        ],
    },
    Topic {
        title: "Use ASI or script mods",
        keywords: "asi loader dll version winmm dinput8 launch options proton",
        body: &[
            "ASI mods need a loader such as version.dll in bin64/. The header shows whether one is installed.",
            "Settings › Diagnostics shows the launch options Proton needs for the loader; set them as default options or per profile.",
        ],
    },
    Topic {
        title: "Back up and restore Pailune",
        keywords: "backup restore safety settings mod list",
        body: &[
            "Settings › Backups › Back up now (or Full backup, which also contains the mod files).",
            "A daily automatic backup is on by default. Restoring needs all mods unlinked and takes a safety backup first.",
        ],
    },
    Topic {
        title: "Protect my save games",
        keywords: "save savegame slot progress backup restore cloud edit money coins",
        body: &[
            "Pailune copies the game's save files every time you press Play (switch it off in Settings › Backups).",
            "Saves tab: Back up saves now, or Restore… an older copy. The current saves are backed up first.",
            "Saves tab: click a slot to see everything it contains and change numbers, e.g. the copper coins in your pouch; Save changes backs up all saves first.",
            "If Steam reports a cloud conflict after a restore, keep the local files.",
        ],
    },
    Topic {
        title: "After a game update",
        keywords: "game update patch broken version verify",
        body: &[
            "When the game changed, Pailune blocks Apply and shows a banner with the steps:",
            "1. Unlink all › 2. Verify files in Steam › 3. Refresh backup › Apply again.",
        ],
    },
    Topic {
        title: "Start over with a clean game",
        keywords: "clean slate reset vanilla remove all",
        body: &[
            "Clean Slate removes all links, restores the game's original metadata and sets other tools' archive folders aside.",
            "Your mods stay in Pailune, disabled. Set-aside folders can be restored in Settings › Diagnostics.",
        ],
    },
    Topic {
        title: "Report a problem",
        keywords: "log bug error debug report crash",
        body: &[
            "Log tab shows what Pailune did, per mod. Settings › Advanced › Open log folder has the full log files.",
            "Set the log level to debug in Settings › Advanced and restart for more detail.",
        ],
    },
    Topic {
        title: "Keyboard shortcuts",
        keywords: "keys shortcut hotkey keyboard",
        body: &[
            "F1 guide · Ctrl+F search mods · Ctrl+I import · Ctrl+Enter apply · F5 rescan · Delete removes the selected mod · Ctrl+Q quits.",
        ],
    },
    Topic {
        title: "Words used in Pailune",
        keywords: "glossary staging overlay profile collection term meaning",
        body: &[
            "Staging: Pailune's folder holding your installed mods.",
            "Apply / Unlink: put links to enabled mods into the game / take them out again.",
            "Load order: the list order; lower mods win conflicts.",
            "Overlay: Pailune's own archive group that carries mods for files inside the game's archives.",
            "Profile: a saved set of enabled mods, order and launch options.",
            "Collection: a mod list from Nexus Mods, installed as one unit.",
        ],
    },
];
