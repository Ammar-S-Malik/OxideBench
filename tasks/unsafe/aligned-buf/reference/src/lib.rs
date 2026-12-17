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
        if !align.is_power_of_two() || align > 4096 {
            return Err(BadAlign(align));
        }
        let ptr =
            NonNull::new(ptr::without_provenance_mut::<u8>(align)).expect("align is non-zero");
        Ok(Self {
            ptr,
            len: 0,
            cap: 0,
            align,
        })
    }

    /// An empty buffer with room for at least `cap` bytes.
    ///
    /// # Errors
    /// As for `new`.
    pub fn with_capacity(cap: usize, align: usize) -> Result<Self, BadAlign> {
        let mut b = Self::new(align)?;
        b.reserve(cap);
        Ok(b)
    }

    /// A buffer of `len` zero bytes.
    ///
    /// # Errors
    /// As for `new`.
    pub fn zeroed(len: usize, align: usize) -> Result<Self, BadAlign> {
        let mut b = Self::new(align)?;
        b.resize(len, 0);
        Ok(b)
    }

    #[must_use]
    pub fn align(&self) -> usize {
        self.align
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.cap
    }

    /// Always a multiple of `align()`, even when empty.
    #[must_use]
    pub fn as_ptr(&self) -> *const u8 {
        self.ptr.as_ptr()
    }

    pub fn as_mut_ptr(&mut self) -> *mut u8 {
        self.ptr.as_ptr()
    }

    fn layout(&self, cap: usize) -> Layout {
        Layout::from_size_align(cap, self.align).expect("capacity overflow")
    }

    /// Makes room for at least `additional` more bytes. Growth at least
    /// doubles the capacity, and is never below 8 bytes.
    ///
    /// # Panics
    /// If the capacity would overflow.
    pub fn reserve(&mut self, additional: usize) {
        let needed = self.len.checked_add(additional).expect("capacity overflow");
        if needed <= self.cap {
            return;
        }
        let new_cap = needed.max(self.cap.saturating_mul(2)).max(8);
        let new_layout = self.layout(new_cap);
        let raw = if self.cap == 0 {
            // SAFETY: `new_layout` has a non-zero size.
            unsafe { alloc::alloc(new_layout) }
        } else {
            // SAFETY: `ptr` was allocated with `self.layout(self.cap)`, and
            // the new size is non-zero and fits a valid layout.
            unsafe { alloc::realloc(self.ptr.as_ptr(), self.layout(self.cap), new_cap) }
        };
        self.ptr = NonNull::new(raw).unwrap_or_else(|| alloc::handle_alloc_error(new_layout));
        self.cap = new_cap;
    }

    pub fn push(&mut self, byte: u8) {
        self.extend_from_slice(&[byte]);
    }

    pub fn extend_from_slice(&mut self, bytes: &[u8]) {
        self.reserve(bytes.len());
        // SAFETY: there is room for `bytes.len()` more bytes after `len`, and
        // `bytes` can't overlap our allocation (we hold `&mut self`).
        unsafe {
            ptr::copy_nonoverlapping(bytes.as_ptr(), self.ptr.as_ptr().add(self.len), bytes.len());
        }
        self.len += bytes.len();
    }

    /// Grows with copies of `value` or shrinks to `new_len`.
    pub fn resize(&mut self, new_len: usize, value: u8) {
        if new_len > self.len {
            let extra = new_len - self.len;
            self.reserve(extra);
            // SAFETY: `reserve` made room for `extra` bytes after `len`.
            unsafe { ptr::write_bytes(self.ptr.as_ptr().add(self.len), value, extra) };
        }
        self.len = new_len;
    }

    pub fn truncate(&mut self, len: usize) {
        self.len = self.len.min(len);
    }

    pub fn clear(&mut self) {
        self.len = 0;
    }

    /// Releases unused capacity; an empty buffer frees its allocation.
    pub fn shrink_to_fit(&mut self) {
        if self.cap == self.len {
            return;
        }
        if self.len == 0 {
            // SAFETY: allocated with this layout and non-zero capacity.
            unsafe { alloc::dealloc(self.ptr.as_ptr(), self.layout(self.cap)) };
            self.ptr =
                NonNull::new(ptr::without_provenance_mut::<u8>(self.align)).expect("non-zero");
        } else {
            // SAFETY: as in `reserve`; `len` is non-zero.
            let raw = unsafe { alloc::realloc(self.ptr.as_ptr(), self.layout(self.cap), self.len) };
            self.ptr = NonNull::new(raw)
                .unwrap_or_else(|| alloc::handle_alloc_error(self.layout(self.len)));
        }
        self.cap = self.len;
    }

    /// The bytes in a plain `Vec<u8>` (which need not keep the alignment).
    #[must_use]
    pub fn into_vec(self) -> Vec<u8> {
        self.to_vec()
    }
}

impl Deref for AlignedBuf {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        // SAFETY: the first `len` bytes are initialized and `ptr` is non-null
        // and suitably aligned for `u8`, even when nothing is allocated.
        unsafe { std::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl DerefMut for AlignedBuf {
    fn deref_mut(&mut self) -> &mut [u8] {
        // SAFETY: as in `deref`, and we hold `&mut self`.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for AlignedBuf {
    fn drop(&mut self) {
        if self.cap > 0 {
            // SAFETY: allocated with this layout.
            unsafe { alloc::dealloc(self.ptr.as_ptr(), self.layout(self.cap)) };
        }
    }
}

impl Clone for AlignedBuf {
    /// A copy with the same alignment and contents.
    fn clone(&self) -> Self {
        let mut b = Self::new(self.align).expect("already valid");
        b.extend_from_slice(self);
        b
    }
}

impl PartialEq for AlignedBuf {
    /// Compares contents only.
    fn eq(&self, other: &Self) -> bool {
        **self == **other
    }
}

impl Eq for AlignedBuf {}

impl fmt::Debug for AlignedBuf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AlignedBuf")
            .field("align", &self.align)
            .field("bytes", &&**self)
            .finish()
    }
}
