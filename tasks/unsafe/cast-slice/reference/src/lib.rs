//! Safe reinterpretation of plain-old-data between types.

use std::fmt;
use std::mem::{align_of, size_of, size_of_val};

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

fn check<A, B>(ptr: *const A, bytes: usize) -> Result<usize, CastError> {
    if size_of::<A>() == 0 || size_of::<B>() == 0 {
        return Err(CastError::ZeroSized);
    }
    if !(ptr as usize).is_multiple_of(align_of::<B>()) {
        return Err(CastError::Alignment);
    }
    if !bytes.is_multiple_of(size_of::<B>()) {
        return Err(CastError::Size);
    }
    Ok(bytes / size_of::<B>())
}

/// Views a slice of one Pod type as a slice of another.
///
/// # Errors
/// If the start isn't aligned for `B`, the length in bytes isn't a multiple
/// of `B`'s size, or either type is zero-sized.
pub fn cast_slice<A: Pod, B: Pod>(a: &[A]) -> Result<&[B], CastError> {
    let len = check::<A, B>(a.as_ptr(), size_of_val(a))?;
    // SAFETY: alignment and size are checked, both types are Pod, and the
    // result borrows `a`.
    Ok(unsafe { std::slice::from_raw_parts(a.as_ptr().cast::<B>(), len) })
}

/// Like [`cast_slice`], mutably.
///
/// # Errors
/// As for [`cast_slice`].
pub fn cast_slice_mut<A: Pod, B: Pod>(a: &mut [A]) -> Result<&mut [B], CastError> {
    let len = check::<A, B>(a.as_ptr(), size_of_val(a))?;
    // SAFETY: as in `cast_slice`; the result borrows `a` mutably and any
    // bit pattern written through it is a valid `A`.
    Ok(unsafe { std::slice::from_raw_parts_mut(a.as_mut_ptr().cast::<B>(), len) })
}

/// The bytes of a value.
pub fn bytes_of<T: Pod>(t: &T) -> &[u8] {
    // SAFETY: Pod values have no padding, so every byte is initialised.
    unsafe { std::slice::from_raw_parts(std::ptr::from_ref(t).cast::<u8>(), size_of::<T>()) }
}

/// Mutable bytes of a value.
pub fn bytes_of_mut<T: Pod>(t: &mut T) -> &mut [u8] {
    // SAFETY: as in `bytes_of`; any bytes written make a valid `T`.
    unsafe { std::slice::from_raw_parts_mut(std::ptr::from_mut(t).cast::<u8>(), size_of::<T>()) }
}

/// Views exactly `size_of::<T>()` bytes as a `T`.
///
/// # Errors
/// `Size` if the length differs, `Alignment` if misaligned, `ZeroSized`
/// for zero-sized `T`.
pub fn from_bytes<T: Pod>(b: &[u8]) -> Result<&T, CastError> {
    if size_of::<T>() == 0 {
        return Err(CastError::ZeroSized);
    }
    if b.len() != size_of::<T>() {
        return Err(CastError::Size);
    }
    match cast_slice::<u8, T>(b)? {
        [one] => Ok(one),
        _ => Err(CastError::Size),
    }
}

/// Copies a `T` out of exactly `size_of::<T>()` bytes at any alignment.
///
/// # Errors
/// `Size` if the length differs.
pub fn read_unaligned<T: Pod>(b: &[u8]) -> Result<T, CastError> {
    if b.len() != size_of::<T>() {
        return Err(CastError::Size);
    }
    // SAFETY: there are exactly enough bytes, any bit pattern is a valid
    // `T`, and `read_unaligned` has no alignment requirement.
    Ok(unsafe { b.as_ptr().cast::<T>().read_unaligned() })
}

/// Splits bytes into as many whole `T`s as fit, copying each (so any
/// alignment works), and returns them with the leftover bytes.
#[must_use]
pub fn read_all<T: Pod>(b: &[u8]) -> (Vec<T>, &[u8]) {
    let size = size_of::<T>();
    if size == 0 {
        return (Vec::new(), b);
    }
    let chunks = b.chunks_exact(size);
    let rest = chunks.remainder();
    let items = chunks
        .map(|c| read_unaligned(c).expect("exact chunk"))
        .collect();
    (items, rest)
}
