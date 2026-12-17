//! `cli_args!`: declare a struct of command-line options and get a parser
//! for it.

use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArgError {
    /// `--help` or `-h` was given; holds the help text.
    Help(String),
    /// A flag that no field matches, as written.
    UnknownFlag(String),
    /// An option at the end of the arguments with no value, as written.
    MissingValue(String),
    /// A required option that was never given (the field name).
    MissingRequired(&'static str),
    /// A value that didn't parse, or a value given to a bool flag.
    BadValue { flag: String, value: String },
    /// An argument that doesn't start with `-`.
    Positional(String),
}

impl fmt::Display for ArgError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Help(h) => f.write_str(h),
            Self::UnknownFlag(a) => write!(f, "unknown flag {a}"),
            Self::MissingValue(a) => write!(f, "{a} needs a value"),
            Self::MissingRequired(n) => write!(f, "--{} is required", n.replace('_', "-")),
            Self::BadValue { flag, value } => write!(f, "bad value {value:?} for {flag}"),
            Self::Positional(a) => write!(f, "unexpected argument {a}"),
        }
    }
}

impl std::error::Error for ArgError {}

/// Declares a struct of command-line options and generates
/// `parse(args) -> Result<Self, ArgError>` and `help() -> String` for it.
#[macro_export]
macro_rules! cli_args {
    ($($input:tt)*) => {
        compile_error!("cli_args! is not implemented yet");
    };
}
