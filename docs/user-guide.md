# Pailune user guide

Pailune installs and manages *Crimson Desert* mods on Linux (Steam with Proton). This guide covers
everything from installation to troubleshooting. Inside the app, **❓ Guide** (or **F1**) shows the
short version with a searchable list of tasks.

## Three things to know

1. **Mods are kept in Pailune's own folder.** Installing, enabling and ordering mods never touches
   the game.
2. **Apply links the enabled mods into the game.** Files a mod replaces are kept as `.bak`.
3. **Unlink all puts the game back exactly as it was.**

## Install Pailune

- **AppImage:** download `Pailune-<version>-x86_64.AppImage`, make it executable
  (`chmod +x`, or *Properties → Allow executing*), and start it. Keep it in a fixed place
  (e.g. `~/Applications`) — browser downloads are routed to the file you register.
- **From source:** install Rust, then in the project folder run `cargo build --release` and
  `packaging/install.sh` (puts `pailune` into `~/.local/bin` and adds a menu entry).

## First start

Pailune looks for Crimson Desert in your Steam libraries (normal, Flatpak and Snap Steam). If it
cannot find the game, it asks for the folder that contains `bin64/` and `meta/`. It then takes a
backup of the game's metadata files and opens the getting-started guide, which walks you through
your first mod: **add a mod → enable it → Apply → Play**.

## Add mods

- **From a file:** *Mods → Import archives / files…* (Ctrl+I) for `.zip`, `.7z`, `.rar`, `.asi`,
  `.dll` or `.json`; *Import folder…* for unpacked mods; or drop files onto the window. Several
  imports run in parallel.
- **From Nexus Mods:** on the *Nexus* tab paste your personal API key (nexusmods.com → your
  account → API keys) and press *Save key*. Press *Make Pailune the nxm:// handler* once; from then
  on the website's **Mod manager download** buttons send files to Pailune, which asks before each
  download. You can also enter a mod's number or address and press *Fetch* to see its files.
- **Collections:** *Nexus → Collections*, paste the collection's address and *Fetch*. Review the
  list (optional mods can be unticked), then *Install*. Premium accounts download everything at
  once; with a free account, open each member's page from the list and click the website's
  download button — Pailune accepts the matching files automatically.

Installed mods appear at the end of the mod list, disabled (unless *Settings → Mods → Enable new
mods* is on).

## Enable, order and apply

- Tick a mod's checkbox to enable it. Nothing changes in the game yet; a banner says
  **Changes not applied**.
- **Load order:** when two mods change the same file, the one **lower in the list wins**. Click a
  mod to open its details and use *Top*, *⏶*, *⏷*, *Bottom*, or type a number into **Move to
  number** and press *Move* (Enter works too).
- **Apply** (Ctrl+Enter) links the enabled mods into the game. The status line tells you what
  happened; problems are listed on the *Log* tab.
- **Unlink all** removes every link and restores the originals.

### What Pailune can install

| Mod contains | What Pailune does |
|--------------|------------------|
| Files under `bin64/` | Linked at the same place. |
| `.asi`, `.dll`, `.ini` plugins | Linked into `bin64/` (needs an ASI loader, see below). |
| Game files for the archives (`files/NNNN/…`, `NNNN/…`, textures `.dds`) | Packed into Pailune's own archive group, which the game reads first. |
| Prebuilt archive groups (`NNNN/0.pamt`, `*.paz`) | Registered under a free group number. |
| Byte-patch JSON mods | Applied to the game file inside the archives; each change is checked against the original bytes. |
| Field-name JSON mods (format 3, `.field.json`) | Raw `old`/`new` changes work on every data table; `set` by field name works for tables whose layout Pailune has derived and verified for your game version, and for item stack sizes (`max_stack_count`). `new_record` appends a copy of a template record to an installed-form table, with optional field changes. Anything else is refused with a reason in the Log tab. |
| `*.css.patch`, `*.css.merge` | Applied to the game's stylesheets. |
| `*.xml.patch` (JSON or `<xml-patch>`), `*.xml.merge` | Applied to the game's XML files; only the changed parts are rewritten. |
| `*.html.patch` (`<html-patch>` or comment directives) | Applied to the game's HTML files with CSS-style selectors. |
| Readmes, screenshots | Kept for you to read (details panel), not deployed. |

### Editing JSON mods

Select a JSON mod: its files appear under **JSON patches** in the details panel. The
**Changes** view lists every change with the original value and the new one; type a new number
(byte strings of 1, 2, 4 or 8 bytes are shown as little-endian numbers) or edit the bytes as
hex. Format-3 mods show record, field and new value. **Raw JSON** edits the whole file. The file
is checked as you type the same way Apply reads it, and *Save* is only possible when it is valid.
Saved edits take effect with the next *Apply*; the original bytes are still verified first.

### Mods with options

Some mods ship several versions in separate folders. The details panel then offers a choice;
only the chosen option is deployed. Press *Apply* after changing it.

JSON mods that ship one file per choice (for example *Fat Stacks* with `…_2x.field.json` up to
`…_100x.field.json`) are handled the same way: files that change the same values are offered as
options, named by their titles, and only the chosen one is applied. JSON files that change
different values are always applied together.

Mods with a **FOMOD installer** (`fomod/ModuleConfig.xml`, common on Nexus Mods) show the
installer's pages in the details panel instead: radio buttons and checkboxes as the author
defined them, with descriptions, recommended choices and pages that appear depending on earlier
answers. Until you change anything, the installer's recommended choices are used. Your choices
are kept with the mod (also in mod lists and backups); press *Apply* after changing them.

### Notifications

When something finishes in the background — a mod installed, changes applied, a backup made, a
scan done — or fails, a short note pops up at the top right (errors stay until clicked). The
🔔 button in the header lists all notes of this session; opening it marks them read. Pop-ups can
be switched off under *Settings → Behavior*; the list keeps collecting.

### Conflicts

A ⚔ badge shows how many files a mod wins and loses against others. The details panel lists them;
move a mod further down to make it win.

JSON mods conflict when they change the same values of a game file — for example two stack-size
mods that both change arrows. The list then names the file and the records involved
(`iteminfo.staticinfobody (Arrow, Pyeonjeon_Arrow) — overridden by Fat Stacks`). JSON mods that
change different values of the same file do not conflict; they are all applied. On the same
values the lower mod wins: its original bytes are checked against the unmodded game, so it
replaces the other mod's value instead of failing.

## Play

**▶ PLAY** starts the game through Steam with the active profile's launch options (or the default
ones from *Settings → Game & launch*). Pending changes are applied first, and your save games are
backed up before the game starts.

**ASI/script mods** need a loader such as `version.dll` in `bin64/` — the header shows whether
one is installed. *Settings → Diagnostics* shows the launch options Proton needs for it (e.g.
`WINEDLLOVERRIDES="version=n,b" %command%`); put them into *Default launch options* or a profile.
Wrapper commands like `gamemoderun %command%` work too.

If the header shows **ASI LOADER OFF**, Steam's launch options do not enable the loader, so no
ASI plugin runs; click the badge to copy the line for *Steam → Crimson Desert → Properties →
Launch options*.

*Settings → Diagnostics → ASI plugins* lists every plugin in the game folder and which mod
installed it (or that it came from elsewhere). Plugins that ship settings (`.ini`) can be edited
in the mod's details panel under **Plugin settings**. Plugins hook the game's code, so they often
break after a game update — check their mod pages for new versions then.

## Profiles

A profile remembers which mods are enabled, their order, and its own launch options. *Profiles → type a name → Save current as*. *Load* switches to a profile (then press
*Apply*). Profiles can be exported to a `.json` file and imported elsewhere.

### Mod lists

A **mod list** describes your whole setup — order, enabled mods, chosen options, and where each
mod came from — so you can keep it, share it or rebuild it on another computer.
*Profiles → Export mod list…* writes a `.json` file; *Import mod list…* applies one: installed
mods are reordered and enabled as listed (found by their Nexus id, else by name). Mods that are
not installed appear in a **missing mods** window: Premium accounts can download them all at
once; otherwise open each mod's Nexus page and use *Mod manager download*, or import the file
yourself. Each mod takes its place in the list as soon as it is installed. Press *Apply* when
you are done.

## Updates

*Nexus → Check updates* marks mods with a newer file on Nexus (or turn on *Settings → Behavior →
Check for mod updates at start*). Select a mod and press *Update…*: Nexus mods show their files,
the download replaces the mod in place; other mods ask for a replacement archive.

## Deleting and undo

*Delete* (or the Delete key) moves a mod to **Recently deleted**. Press **↩ Undo** in the status bar
or restore it from the list below the mods. The newest 20 deleted mods are kept (*Settings →
Mods*). If you prefer a question before each delete, turn on *Settings → Behavior → Ask before
deleting a mod*.

## Backups

- **Pailune backups** (*Settings → Backups*): settings, mod list, order, options, profiles and
  collections; a *Full backup* also contains the mod files. One is taken automatically each day.
  Restoring needs all mods unlinked and takes a safety backup first.
- **Save games** (*Saves* tab): copied before every Play and on request (*Back up saves now*).
  *Restore…* puts an older copy back after backing up the current saves. If Steam then reports a
  cloud conflict, keep the local files.

## Saves

The **Saves** tab lists every slot with level and save time, and the save backups below. Click a
slot to open it on the right: everything the save contains (character, inventory, quests, …),
searchable.

### Editing a save

In an open save, every number, flag and other fixed-size value is a text field. Type a new value
(it turns orange; red means it is not valid for that field, e.g. a negative number where only
positive ones fit), then **Save changes…**. The changes are listed above the button. Copper
coins in your pouch have their own field at the top.

Saving needs the game closed. All save games are backed up first (listed under *Save games*,
label `before-edit`), the file is rewritten and read back before it replaces the old one, so a
failed write changes nothing. Only values change — nothing is added or removed. If Steam
reports a cloud conflict afterwards, keep the local files.

## After a game update

When the game's files change, Pailune blocks *Apply* and shows a yellow banner with three steps:
**1. Unlink all → 2. Verify files in Steam → 3. Refresh backup**. Then apply again. This keeps
Pailune's backups in step with the new game version.

## Start over

*More → Clean slate…* unlinks and disables every mod, restores the game's original metadata and
sets aside archive folders that other tools added (restorable in *Settings → Diagnostics*). Your
mods stay in Pailune.

## Settings

| Page | What you can change |
|------|---------------------|
| Appearance | Theme (System/Dark/Light), size 80–200 %, density, reduce motion — previewed live. |
| Behavior | Ask before deleting, update check at start, show the guide at start. |
| Mods | Enable new mods, how many deleted mods to keep. |
| Game & launch | Game folder, Steam app id, apply before Play, default launch options. |
| Nexus Mods | Game domain (the API key is on the Nexus tab). |
| Backups | Daily backup, how many to keep, save backups before Play, the backup lists. |
| Advanced | Parallel jobs, log level, days of logs (take effect after a restart). |
| Diagnostics | Game version and archives, Proton prefix, ASI launch options, metadata backup, file locations. |

Press **Save** to keep changes or **Discard** to drop them; each page can be reset to defaults.

## Visual Mod Creator (No-Code)

The **Visual Creator** tab allows you to design gameplay mods visually through a node graph without writing code or editing JSON:

- **Canvas & Navigation:** Pan with left-drag (on blank space) or middle-drag; zoom smoothly with the mouse wheel (50% to 200%).
- **Adding Nodes:** Use the **+ Add Node** menu to spawn:
  - *Item Query / Drop Table Query*: Filter game assets by name or ID.
  - *Math Operators*: Calculate dynamic multipliers (`Multiply`, `Add`, `Subtract`, `Set`, `Min`, `Max`).
  - *Set Item Stack Limit*: Change inventory stacking limits (e.g. arrows, potions, materials).
  - *Modify Drop Rate / Drop Count*: Adjust loot chances (up to 100%) and item quantity ranges.
  - *Mod Target*: Metadata configuration (`title`, `author`, `version`, `description`).
- **Connecting Sockets:** Click any output socket on the right of a node, then click a compatible input socket on another node. Sockets are color-coded by type (`ItemRef` blue, `DropTableRef` purple, `Number` green, `Boolean` yellow, `Text` grey). Right-click cancels an in-progress wire.
- **Starter Templates:** Quick presets from the **Templates** dropdown:
  - *Mega Stacks (Arrows & Potions)*: Increases ammunition and consumable stacks to 999.
  - *Hunting & Animal Yields*: Sets animal hunting drops to 100% chance and high quantity.
  - *Crate Coin Rewards*: Multiplies breakable loot crate coin yields.
- **Testing & Exporting:**
  - **⚡ Apply & Deploy:** Compiles the graph into a verified Format-3 `.field.json` patch, stages it, enables it in your load order, and deploys it immediately.
  - **▶ Test (Launch):** Applies the mod and starts the game.
  - **📦 Export to ZIP:** Packages a standalone distribution `.zip` in `~/.local/share/pailune/exports/` complete with `modinfo.json`, `graph.json` (for future visual re-editing), and a generated `README.md`.

## Game Data Browser

The **Data Browser** tab opens the game's internal binary static info tables (`iteminfo.pabgb`, `dropsetinfo.pabgb`, `wantedinfo.pabgb`):

- **Search & Inspection:** Filter by item name, item key, or drop set ID. Pailune decodes records, subfields, arrays, and enums into formatted JSON.
- **Inject into Mod:** Select any record, customize its fields, and click **Inject into Mod** to generate a format-3 patch inside any staged mod or create a new one.

## Developing Native ASI Mods

For executable function hooking and custom runtime features, Pailune includes an integrated SDK:

- **Create Mod Project:** On the *Mods* tab, click **🛠 SDK Project…** to scaffold a project:
  - *Rust (`cdylib`)*: Scaffolds a complete Cargo workspace targeting `x86_64-pc-windows-gnu` with pattern scanning helpers (`find_pattern`).
  - *C++ (MinGW)*: Scaffolds a CMake/Makefile project with MinGW-w64 static CRT linking and memory patch harnesses.
- **Building from Linux:** Press **Build Project** or run `pailune build-project <path>` to compile an x64 Windows DLL directly from Linux.
- **Live Plugin Logs:** Plugins writing to `bin64/<name>.log` can be monitored in real time under *Settings → Diagnostics → ASI plugins* or via `pailune plugin-log <name>`.

## Command line and AI agents

Everything important also works without the window. Read-only commands work while the window is
open; commands that change something need the window closed (they use the same safety rules).

```sh
pailune status                    # game, mods, links, pending changes
pailune list                      # load order
pailune install ~/Downloads/SomeMod.zip
pailune enable "Some Mod"         # or: pailune enable --all
pailune move "Some Mod" 3         # load-order number
pailune apply                     # link into the game
pailune unlink
pailune profile save Vanilla+     # / pailune profile load Vanilla+
pailune export setup.json         # / pailune import setup.json
pailune backup --full             # / pailune backups, pailune restore <file> --yes
pailune clean-slate --yes
pailune launch
pailune log --mod "Some Mod" --limit 20
pailune saves                     # save slots: level, time
pailune save 1 --find ItemSaveData  # what a save contains (read-only)
pailune build-project ~/src/MyMod  # compile Rust/C++ ASI mod to Windows x64 DLL
pailune plugin-log MyMod          # inspect live plugin log from bin64/
```

Add `--json` for machine-readable output (`{"ok", "message", "data"}`); the exit code is 0 on
success, 1 on failure. Operations that cannot be undone need `--yes`.

**AI agents (MCP).** `pailune mcp` runs a [Model Context Protocol](https://modelcontextprotocol.io)
server on standard input/output with the same operations as tools (`status`, `list_mods`,
`install_mods`, `enable_mods`, `move_mod`, `apply`, `launch_game`, …). Register it with your
agent, for example in Claude Code: `claude mcp add pailune -- pailune mcp`. `clean_slate` and
`restore_backup` require `confirm: true`.

## Keyboard shortcuts

| Keys | Action |
|------|--------|
| F1 | Open the guide |
| Ctrl+F | Search mods |
| Ctrl+I | Import files |
| Ctrl+Enter | Apply |
| Ctrl+Q | Quit Pailune (also *More → Quit Pailune*) |
| F5 | Rescan the staging folder |
| Delete | Delete the selected mod (undoable) |

## Troubleshooting

| Problem | What to do |
|---------|------------|
| A mod has no effect | Check its ⚔ conflicts and move it lower; check the *Log* tab for skipped files or failed patches; ASI mods need a loader and launch options. |
| "Changes not applied" stays | Press *Apply*; if it is blocked, read the status line (game running, a job running, or a game update). |
| The game does not start | Start it once from Steam so the Proton prefix exists; check *Settings → Diagnostics*. |
| Browser downloads do not reach Pailune | *Nexus → Make Pailune the nxm:// handler* again (needed after moving the AppImage). |
| Something went wrong after an update | Follow the yellow banner; or *More → Clean slate…*. |
| Reporting a bug | *Settings → Advanced → Open log folder*; set the log level to `debug` and restart for detail. |

## Where Pailune keeps its files

Settings in `~/.config/pailune/config.toml`; everything else in `~/.local/share/pailune/` (mods in
`staging/`, backups in `backups/` and `save-backups/`, logs in `logs/`). See
[data-model.md](data-model.md) for the full list.

## Removing Pailune

Press **Unlink all** first (the game is then exactly as before), then delete the AppImage or
`~/.local/bin/pailune`, and optionally `~/.config/pailune/`, `~/.local/share/pailune/` and
`~/.local/share/applications/pailune*.desktop`.
