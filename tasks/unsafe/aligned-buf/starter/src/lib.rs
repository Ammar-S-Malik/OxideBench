//! A growable byte buffer whose storage always starts at a chosen
//! alignment, for code that hands buffers to SIMD routines or devices.

use std::alloc::{self, Layout};
use std::fmt;
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BadAlign(pub usize);

pub struct AlignedBuf {
    ptr: NonNull<u8>,
    len: usize,
    cap: usize,
    align: usize,
}

// SAFETY: `AlignedBuf` owns its allocation exclusively, like `Vec<u8>`.
unsafe impl Send for AlignedBuf {}
// SAFETY: shared access only reads the bytes.
unsafe impl Sync for AlignedBuf {}

impl AlignedBuf {
    /// An empty buffer. Allocates nothing. `align` must be a power of two
    /// no larger than 4096.
    ///
    /// # Errors
    /// `BadAlign` for any other alignment.
    pub fn new(align: usize) -> Result<Self, BadAlign> {
        let _ = align;
        todo!()
    }

    /// An empty buffer with room for at least `cap` bytes.
    ///
    /// # Errors
    /// As for `new`.
    pub fn with_capacity(cap: usize, align: usize) -> Result<Self, BadAlign> {
        let _ = (cap, align);
        todo!()
    }

    /// A buffer of `len` zero bytes.
    ///
    /// # Errors
    /// As for `new`.
    pub fn zeroed(len: usize, align: usize) -> Result<Self, BadAlign> {
        let _ = (len, align);
        todo!()
    }

    #[must_use]
    pub fn align(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// Always a multiple of `align()`, even when empty.
    #[must_use]
    pub fn as_ptr(&self) -> *const u8 {
        todo!()
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        todo!()
    }

    fn layout(&self, cap: usize) -> Layout {
        let _ = cap;
        todo!()
    }

    /// Makes room for at least `additional` more bytes. Growth at least
    /// doubles the capacity, and is never below 8 bytes.
    ///
    /// # Panics
    /// If the capacity would overflow.
    pub fn reserve(&mut self, additional: usize) {
        let _ = additional;
        todo!()
    }

    pub fn push(&mut self, byte: u8) {
        let _ = byte;
        todo!()
    }

    pub fn extend_from_slice(&mut self, bytes: &[u8]) {
        let _ = bytes;
        todo!()
    }

    /// Grows with copies of `value` or shrinks to `new_len`.
    pub fn resize(&mut self, new_len: usize, value: u8) {
        let _ = (new_len, value);
        todo!()
    }

    pub fn truncate(&mut self, len: usize) {
        let _ = len;
        todo!()
    }

    pub fn clear(&mut self) {
        todo!()
    }

    /// Releases unused capacity; an empty buffer frees its allocation.
    pub fn shrink_to_fit(&mut self) {
        todo!()
    }

    /// The bytes in a plain `Vec<u8>` (which need not keep the alignment).
    #[must_use]
    pub fn into_vec(self) -> Vec<u8> {
        todo!()
    }
}

impl Deref for AlignedBuf {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        todo!()
    }
}

impl DerefMut for AlignedBuf {
    fn deref_mut(&mut self) -> &mut [u8] {
        todo!()
    }
}

impl Drop for AlignedBuf {
    fn drop(&mut self) {
        todo!()
    }
}

impl Clone for AlignedBuf {
    /// A copy with the same alignment and contents.
    fn clone(&self) -> Self {
        todo!()
    }
}

impl PartialEq for AlignedBuf {
    /// Compares contents only.
    fn eq(&self, other: &Self) -> bool {
        let _ = other;
        todo!()
    }
}

impl Eq for AlignedBuf {}

impl fmt::Debug for AlignedBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!()
    }
}
