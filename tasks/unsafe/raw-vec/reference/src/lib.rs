//! A growable array built directly on `std::alloc`.

use std::alloc::{self, Layout};
use std::fmt;
use std::marker::PhantomData;
use std::mem::{self, ManuallyDrop};
use std::ops::{Deref, DerefMut};
use std::ptr::{self, NonNull};
use std::slice;

/// A growable array that manages its own allocation.
pub struct MyVec<T> {
    ptr: NonNull<T>,
    cap: usize,
    len: usize,
    _owns: PhantomData<T>,
}

// SAFETY: `MyVec<T>` owns its values exactly like `Vec<T>`, so sending or
// sharing it is sound whenever sending or sharing a `T` is.
unsafe impl<T: Send> Send for MyVec<T> {}
// SAFETY: as above; `&MyVec<T>` only gives out `&T`.
unsafe impl<T: Sync> Sync for MyVec<T> {}

impl<T> MyVec<T> {
    const IS_ZST: bool = mem::size_of::<T>() == 0;

    #[must_use]
    pub const fn new() -> Self {
        Self {
            ptr: NonNull::dangling(),
            cap: if Self::IS_ZST { usize::MAX } else { 0 },
            len: 0,
            _owns: PhantomData,
        }
    }

    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let mut v = Self::new();
        if !Self::IS_ZST && capacity > 0 {
            v.grow_to(capacity);
        }
        v
    }

    /// Reallocates to exactly `new_cap` slots. Only for non-zero-sized `T`.
    fn grow_to(&mut self, new_cap: usize) {
        debug_assert!(!Self::IS_ZST && new_cap > self.cap);
        let new_layout = Layout::array::<T>(new_cap).expect("capacity overflow");
        let raw = if self.cap == 0 {
            // SAFETY: `T` is not zero-sized and `new_cap > 0`, so the layout
            // has a non-zero size.
            unsafe { alloc::alloc(new_layout) }
        } else {
            let old_layout = Layout::array::<T>(self.cap).expect("valid layout");
            // SAFETY: `self.ptr` was allocated with `old_layout` by this
            // allocator, and the new size is non-zero and was checked by
            // `Layout::array`.
            unsafe {
                alloc::realloc(
                    self.ptr.as_ptr().cast::<u8>(),
                    old_layout,
                    new_layout.size(),
                )
            }
        };
        self.ptr = match NonNull::new(raw.cast::<T>()) {
            Some(p) => p,
            None => alloc::handle_alloc_error(new_layout),
        };
        self.cap = new_cap;
    }

    fn grow(&mut self) {
        assert!(!Self::IS_ZST, "capacity overflow");
        let new_cap = if self.cap == 0 {
            4
        } else {
            self.cap.checked_mul(2).expect("capacity overflow")
        };
        self.grow_to(new_cap);
    }

    pub fn push(&mut self, value: T) {
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY: `len < cap`, so the slot is inside the allocation (for a
        // zero-sized `T` any aligned, non-null pointer is valid).
        unsafe { self.ptr.as_ptr().add(self.len).write(value) };
        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        self.len -= 1;
        // SAFETY: the slot at the old last index holds an initialised value,
        // and lowering `len` first means it is never read again.
        Some(unsafe { self.ptr.as_ptr().add(self.len).read() })
    }

    /// # Panics
    ///
    /// Panics if `index > len`.
    pub fn insert(&mut self, index: usize, value: T) {
        assert!(
            index <= self.len,
            "insertion index (is {index}) should be <= len (is {})",
            self.len
        );
        if self.len == self.cap {
            self.grow();
        }
        // SAFETY: `index <= len < cap`, so shifting the `len - index` values
        // after `index` one slot to the right stays inside the allocation.
        unsafe {
            let p = self.ptr.as_ptr().add(index);
            ptr::copy(p, p.add(1), self.len - index);
            p.write(value);
        }
        self.len += 1;
    }

    /// # Panics
    ///
    /// Panics if `index >= len`.
    pub fn remove(&mut self, index: usize) -> T {
        assert!(
            index < self.len,
            "removal index (is {index}) should be < len (is {})",
            self.len
        );
        // SAFETY: `index < len`, so the slot is initialised. The values after
        // it are moved one slot left over it, and `len` is lowered, so the old
        // last slot is never read again.
        unsafe {
            let p = self.ptr.as_ptr().add(index);
            let value = p.read();
            ptr::copy(p.add(1), p, self.len - index - 1);
            self.len -= 1;
            value
        }
    }

    pub fn truncate(&mut self, len: usize) {
        if len >= self.len {
            return;
        }
        let tail = self.len - len;
        self.len = len;
        // SAFETY: the `tail` values from index `len` are initialised and, with
        // `len` lowered first, no longer reachable, so each is dropped once.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                self.ptr.as_ptr().add(len),
                tail,
            ));
        }
    }

    pub fn clear(&mut self) {
        self.truncate(0);
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.cap
    }
}

/// Frees an allocation of `cap` slots made by `MyVec`.
///
/// # Safety
///
/// `ptr` and `cap` must come from a `MyVec<T>` that no longer uses them.
unsafe fn free<T>(ptr: NonNull<T>, cap: usize) {
    if mem::size_of::<T>() != 0 && cap > 0 {
        let layout = Layout::array::<T>(cap).expect("valid layout");
        // SAFETY: the caller guarantees `ptr` was allocated with this layout
        // and is not used again.
        unsafe { alloc::dealloc(ptr.as_ptr().cast::<u8>(), layout) };
    }
}

impl<T> Drop for MyVec<T> {
    fn drop(&mut self) {
        self.clear();
        // SAFETY: `self` is being dropped, so the allocation is unused.
        unsafe { free(self.ptr, self.cap) };
    }
}

impl<T> Default for MyVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Deref for MyVec<T> {
    type Target = [T];

    fn deref(&self) -> &[T] {
        // SAFETY: the first `len` slots are initialised, and `ptr` is
        // non-null and aligned even when nothing is allocated.
        unsafe { slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }
}

impl<T> DerefMut for MyVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        // SAFETY: as in `deref`, and `&mut self` makes the borrow unique.
        unsafe { slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl<T: fmt::Debug> fmt::Debug for MyVec<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T: Clone> Clone for MyVec<T> {
    fn clone(&self) -> Self {
        let mut out = Self::with_capacity(self.len);
        for v in self {
            out.push(v.clone());
        }
        out
    }
}

impl<T> Extend<T> for MyVec<T> {
    fn extend<I: IntoIterator<Item = T>>(&mut self, iter: I) {
        for v in iter {
            self.push(v);
        }
    }
}

impl<T> FromIterator<T> for MyVec<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut v = Self::new();
        v.extend(iter);
        v
    }
}

impl<'a, T> IntoIterator for &'a MyVec<T> {
    type Item = &'a T;
    type IntoIter = slice::Iter<'a, T>;

    fn into_iter(self) -> slice::Iter<'a, T> {
        self.iter()
    }
}

impl<'a, T> IntoIterator for &'a mut MyVec<T> {
    type Item = &'a mut T;
    type IntoIter = slice::IterMut<'a, T>;

    fn into_iter(self) -> slice::IterMut<'a, T> {
        self.iter_mut()
    }
}

/// Owning iterator returned by `MyVec::into_iter`.
pub struct IntoIter<T> {
    buf: NonNull<T>,
    cap: usize,
    start: usize,
    end: usize,
    _owns: PhantomData<T>,
}

// SAFETY: `IntoIter<T>` owns the remaining values, like `MyVec<T>`.
unsafe impl<T: Send> Send for IntoIter<T> {}
// SAFETY: `&IntoIter<T>` gives no access to the values.
unsafe impl<T: Sync> Sync for IntoIter<T> {}

impl<T> IntoIterator for MyVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        let me = ManuallyDrop::new(self);
        IntoIter {
            buf: me.ptr,
            cap: me.cap,
            start: 0,
            end: me.len,
            _owns: PhantomData,
        }
    }
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        if self.start == self.end {
            return None;
        }
        // SAFETY: slots `start..end` are initialised and not yet yielded;
        // raising `start` means this one is never read again.
        let value = unsafe { self.buf.as_ptr().add(self.start).read() };
        self.start += 1;
        Some(value)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.end - self.start;
        (n, Some(n))
    }
}

impl<T> DoubleEndedIterator for IntoIter<T> {
    fn next_back(&mut self) -> Option<T> {
        if self.start == self.end {
            return None;
        }
        self.end -= 1;
        // SAFETY: as in `next`, from the other end.
        Some(unsafe { self.buf.as_ptr().add(self.end).read() })
    }
}

impl<T> ExactSizeIterator for IntoIter<T> {}

impl<T> Drop for IntoIter<T> {
    fn drop(&mut self) {
        let rest = self.end - self.start;
        self.end = self.start;
        // SAFETY: the `rest` values from `start` are initialised and were not
        // yielded; afterwards the allocation came from the original `MyVec`.
        unsafe {
            ptr::drop_in_place(ptr::slice_from_raw_parts_mut(
                self.buf.as_ptr().add(self.start),
                rest,
            ));
            free(self.buf, self.cap);
        }
    }
}
