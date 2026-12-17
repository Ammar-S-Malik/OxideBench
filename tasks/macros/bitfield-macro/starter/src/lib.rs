//! A `bitfield!` macro for packing small fields into one integer.

/// One field of a bitfield struct: `width` bits starting at bit `offset`
/// (bit 0 is the least significant).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Field {
    pub name: &'static str,
    pub offset: u32,
    pub width: u32,
}

/// Defines bitfield structs. See the task description.
#[macro_export]
macro_rules! bitfield {
    ($($tt:tt)*) => {
        compile_error!("bitfield! is not written yet");
    };
}
