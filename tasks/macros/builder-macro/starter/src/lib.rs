use std::fmt;

/// A required field was not set before `build`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MissingField(pub &'static str);

impl fmt::Display for MissingField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "missing field `{}`", self.0)
    }
}

impl std::error::Error for MissingField {}

/// Defines a struct and a builder for it.
#[macro_export]
macro_rules! builder {
    ($($input:tt)*) => {};
}
