use std::fmt;

/// An event that has no transition from the current state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidTransition<S, E> {
    pub from: S,
    pub event: E,
}

impl<S: fmt::Debug, E: fmt::Debug> fmt::Display for InvalidTransition<S, E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no transition from {:?} on {:?}", self.from, self.event)
    }
}

impl<S: fmt::Debug, E: fmt::Debug> std::error::Error for InvalidTransition<S, E> {}

/// Defines a finite state machine from a transition table.
#[macro_export]
macro_rules! state_machine {
    ($($input:tt)*) => {};
}
