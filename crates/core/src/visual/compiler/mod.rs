//! Compiles visual node graphs into game-ready mod artifacts.
//!
//! Evaluates the graph connections, resolves sources to targets, applies
//! math operations, and outputs format-3 table patches (`.field.json`),
//! metadata (`modinfo.json`), and generated documentation (`README.md`).

mod artifact;
mod compile;
mod drops;
mod inputs;
mod intents;
mod readme;
mod stack;

pub use artifact::CompiledMod;
pub use compile::compile;
use drops::set_drop_quantity;
use drops::set_drop_rate;
use inputs::incoming_nodes;
use inputs::resolve_numeric_input;
use intents::Collected;
use intents::add_node_intents;
use intents::push_intent;
use readme::generate_readme;
use stack::set_stack_limit;
