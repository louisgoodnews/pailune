//! Reducers: state transitions as free functions that take the state and
//! return the new state, so no method has to take `&mut self`.

mod notices;

pub(super) use notices::apply_notice;
