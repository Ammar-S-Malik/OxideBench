//! An `enum_dispatch!` macro: trait dispatch through an enum instead of `dyn`.

/// Defines a dispatching enum. See the task description.
#[macro_export]
macro_rules! enum_dispatch {
    ($($tt:tt)*) => {
        compile_error!("enum_dispatch! is not written yet");
    };
}
