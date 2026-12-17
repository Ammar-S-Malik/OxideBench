//! `newtype!`: declare wrapper types and pick the trait impls they forward
//! to the wrapped value.

/// Defines one or more newtypes. See the task description for the syntax.
#[macro_export]
macro_rules! newtype {
    ($($input:tt)*) => {
        compile_error!("newtype! is not implemented yet");
    };
}
