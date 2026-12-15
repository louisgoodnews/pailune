//! Visual Mod Creator page: toolbar, node canvas and live diff preview.
//!
//! The page is split by purpose. `page` lays out the parts, `canvas` and its
//! helpers draw the node graph, and the remaining modules each handle one piece
//! of the toolbar or the diff preview.

mod add_menu;
mod canvas;
mod card;
mod diff_preview;
mod frame;
mod grid;
mod ids;
mod menu_actions;
mod menu_sources;
mod navigation;
mod node_controls;
mod nodes;
mod page;
mod socket_color;
mod sockets;
mod templates;
mod toolbar;
mod wires;

pub use page::show;
