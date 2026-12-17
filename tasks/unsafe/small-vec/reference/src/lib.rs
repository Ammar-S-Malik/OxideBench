//! A vector that keeps its first `N` values inline.

use std::fmt;
use std::mem::{self, MaybeUninit};
use std::ops::{Deref, DerefMut};
use std::ptr;
use std::slice;

enum Storage<T, const N: usize> {
    /// The first `len` slots are initialised.
    Inline {
        buf: [MaybeUninit<T>; N],
        len: usize,
    },
    Heap(Vec<T>),
}

/// A vector that stores up to `N` values inline before using the heap.
pub struct SmallVec<T, const N: usize> {
    storage: Storage<T, N>,
}

impl<T, const N: usize> SmallVec<T, N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            storage: Storage::Inline {
                buf: [const { MaybeUninit::uninit() }; N],
                len: 0,
            },
        }
    }

    pub fn push(&mut self, value: T) {
        match &mut self.storage {
            Storage::Inline { buf, len } if *len < N => {
                buf[*len].write(value);
                *len += 1;
            }
            Storage::Inline { buf, len } => {
                let mut heap = Vec::with_capacity((N * 2).max(4));
                let count = mem::replace(len, 0);
                for slot in &buf[..count] {
                    // SAFETY: slots below the old `len` are initialised, and
                    // `len` is already 0, so each value is moved out once and
                    // never read or dropped from the inline buffer again.
                    heap.push(unsafe { slot.assume_init_read() });
                }
                heap.push(value);
                self.storage = Storage::Heap(heap);
            }
            Storage::Heap(v) => v.push(value),
        }
    }

    pub fn pop(&mut self) -> Option<T> {
        match &mut self.storage {
            Storage::Inline { buf, len } => {
                if *len == 0 {
                    return None;
                }
                *len -= 1;
                // SAFETY: the slot at the old last index is initialised, and
                // lowering `len` first means it is never read again.
                Some(unsafe { buf[*len].assume_init_read() })
            }
            Storage::Heap(v) => v.pop(),
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        match &self.storage {
            Storage::Inline { len, .. } => *len,
            Storage::Heap(v) => v.len(),
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use]
    pub fn spilled(&self) -> bool {
        matches!(self.storage, Storage::Heap(_))
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        match &self.storage {
            Storage::Inline { .. } => N,
            Storage::Heap(v) => v.capacity(),
        }
    }

    pub fn clear(&mut self) {
        match &mut self.storage {
            Storage::Inline { buf, len } => {
                let count = mem::replace(len, 0);
                // SAFETY: the first `count` slots are initialised and, with
                // `len` set to 0 first, unreachable afterwards, so each value
                // is dropped exactly once.
                unsafe {
                    ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                        buf.as_mut_ptr().cast::<T>(),
                        count,
                    ));
                }
            }
            Storage::Heap(v) => v.clear(),
        }
    }
}

impl<T, const N: usize> Drop for SmallVec<T, N> {
    fn drop(&mut self) {
        // The heap `Vec` drops itself; inline values need dropping by hand.
        self.clear();
    }
}

impl<T, const N: usize> Default for SmallVec<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Deref for SmallVec<T, N> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        match &self.storage {
            // SAFETY: the first `len` slots are initialised, and
            // `MaybeUninit<T>` has the same layout as `T`.
            Storage::Inline { buf, len } => unsafe {
                slice::from_raw_parts(buf.as_ptr().cast::<T>(), *len)
            },
            Storage::Heap(v) => v,
        }
    }
}

impl<T, const N: usize> DerefMut for SmallVec<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        match &mut self.storage {
            // SAFETY: as in `deref`, and `&mut self` makes the borrow unique.
            Storage::Inline { buf, len } => unsafe {
                slice::from_raw_parts_mut(buf.as_mut_ptr().cast::<T>(), *len)
            },
            Storage::Heap(v) => v,
        }
    }
}

impl<T: fmt::Debug, const N: usize> fmt::Debug for SmallVec<T, N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: Clone, const N: usize> Clone for SmallVec<T, N> {
    fn clone(&self) -> Self {
        self.iter().cloned().collect()
    }
}

impl<T, const N: usize> Extend<T> for SmallVec<T, N> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for v in iter {
            self.push(v);
        }
    }
}

impl<T, const N: usize> FromIterator<T> for SmallVec<T, N> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut v = Self::new();
        v.extend(iter);
        v
    }
}
