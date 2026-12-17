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
    (
        $(#[$meta:meta])*
        $vis:vis machine $name:ident ($state:ident, $event:ident) {
            states: [$($s:ident),+ $(,)?],
            events: [$($e:ident),+ $(,)?],
            initial: $initial:ident,
            transitions: { $($from:ident + $on:ident => $to:ident),* $(,)? } $(,)?
        }
    ) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $state { $($s),+ }

        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        $vis enum $event { $($e),+ }

        $(#[$meta])*
        $vis struct $name {
            state: $state,
        }

        impl $name {
            /// A machine in the initial state.
            #[must_use]
            pub fn new() -> Self {
                Self { state: $state::$initial }
            }

            /// The current state.
            #[must_use]
            pub fn state(&self) -> $state {
                self.state
            }

            /// Every transition, in table order.
            #[must_use]
            pub fn transitions() -> &'static [($state, $event, $state)] {
                &[$(($state::$from, $event::$on, $state::$to)),*]
            }

            fn target(from: $state, event: $event) -> ::core::option::Option<$state> {
                Self::transitions()
                    .iter()
                    .find(|row| row.0 == from && row.1 == event)
                    .map(|row| row.2)
            }

            /// Whether `event` has a transition from the current state.
            #[must_use]
            pub fn can_fire(&self, event: $event) -> bool {
                Self::target(self.state, event).is_some()
            }

            /// Applies `event`, returning the new state.
            pub fn fire(
                &mut self,
                event: $event,
            ) -> ::core::result::Result<$state, $crate::InvalidTransition<$state, $event>> {
                match Self::target(self.state, event) {
                    ::core::option::Option::Some(next) => {
                        self.state = next;
                        ::core::result::Result::Ok(next)
                    }
                    ::core::option::Option::None => ::core::result::Result::Err(
                        $crate::InvalidTransition { from: self.state, event },
                    ),
                }
            }
        }

        impl ::core::default::Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }
    };
}
