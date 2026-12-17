//! Safe reinterpretation of plain-old-data between types.

use std::fmt;

/// Types where every bit pattern is a valid value and there is no padding.
///
/// # Safety
/// Implement only for types that are `Copy`, contain no padding bytes, no
/// pointers or references, and are valid for any bit pattern.
pub unsafe trait Pod: Copy + 'static {}

macro_rules! pod {
    ($($t:ty),*) => { $(
        // SAFETY: primitive numbers are valid for every bit pattern.
        unsafe impl Pod for $t {}
    )* };
}

pod!(
    u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128, isize, f32, f64
);

// SAFETY: an array of Pod has no padding between elements.
unsafe impl<T: Pod, const N: usize> Pod for [T; N] {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CastError {
    /// The data isn't aligned for the target type.
    Alignment,
    /// The byte length doesn't fit the target type.
    Size,
    /// One of the types is zero-sized.
    ZeroSized,
}

impl fmt::Display for CastError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Alignment => "misaligned",
            Self::Size => "wrong size",
            Self::ZeroSized => "zero-sized type",
        })
    }
}

impl std::error::Error for CastError {}

/// Views a slice of one Pod type as a slice of another.
///
/// # Errors
/// If the start isn't aligned for `B`, the length in bytes isn't a multiple
/// of `B`'s size, or either type is zero-sized.
pub fn cast_slice<A: Pod, B: Pod>(a: &[A]) -> Result<&[B], CastError> {
    let _ = a;
    todo!()
}

/// Like [`cast_slice`], mutably.
///
/// # Errors
/// As for [`cast_slice`].
pub fn cast_slice_mut<A: Pod, B: Pod>(a: &mut [A]) -> Result<&mut [B], CastError> {
    let _ = a;
    todo!()
}

/// The bytes of a value.
pub fn bytes_of<T: Pod>(t: &T) -> &[u8] {
    let _ = t;
    todo!()
}

/// Mutable bytes of a value.
pub fn bytes_of_mut<T: Pod>(t: &mut T) -> &mut [u8] {
    let _ = t;
    todo!()
}

/// Views exactly `size_of::<T>()` bytes as a `T`.
///
/// # Errors
/// `Size` if the length differs, `Alignment` if misaligned, `ZeroSized`
/// for zero-sized `T`.
pub fn from_bytes<T: Pod>(b: &[u8]) -> Result<&T, CastError> {
    let _ = b;
    todo!()
}

/// Copies a `T` out of exactly `size_of::<T>()` bytes at any alignment.
///
/// # Errors
/// `Size` if the length differs.
pub fn read_unaligned<T: Pod>(b: &[u8]) -> Result<T, CastError> {
    let _ = b;
    todo!()
}

/// Splits bytes into as many whole `T`s as fit, copying each (so any
/// alignment works), and returns them with the leftover bytes.
#[must_use]
pub fn read_all<T: Pod>(b: &[u8]) -> (Vec<T>, &[u8]) {
    let _ = b;
    todo!()
}
