//! `units!` declares physical quantities and their units as distinct types,
//! with conversions between every pair of units of the same quantity.

#[macro_export]
macro_rules! units {
    ($($input:tt)*) => {
        ::core::compile_error!("units! is not implemented yet");
    };
}
