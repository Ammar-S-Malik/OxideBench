use std::fmt;

/// Returned when a string names no variant.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseEnumError {
    pub type_name: &'static str,
    pub input: String,
}

impl fmt::Display for ParseEnumError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown {} variant: {:?}", self.type_name, self.input)
    }
}

impl std::error::Error for ParseEnumError {}

/// Defines an enum whose variants map to fixed strings.
#[macro_export]
macro_rules! string_enum {
    ($($input:tt)*) => {};
}
