//! A bump allocator: hands out references into large chunks of memory and
//! frees them all at once.

use std::fmt;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

pub struct Bump {
    _todo: (),
}

impl Bump {
    /// A bump allocator whose first chunk holds `capacity` bytes (at least 1).
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let _ = capacity;
        todo!()
    }

    /// Total bytes handed out since creation or the last `reset`, not
    /// counting alignment padding.
    #[must_use]
    pub fn allocated_bytes(&self) -> usize {
        todo!()
    }

    /// How many chunks the allocator owns.
    #[must_use]
    pub fn chunk_count(&self) -> usize {
        todo!()
    }

    /// Moves `value` into the allocator and returns a reference to it.
    ///
    /// # Panics
    /// If `T` has drop glue: values are never dropped, so only types that
    /// don't need dropping are allowed.
    pub fn alloc<T>(&self, value: T) -> BumpRef<'_, T> {
        let _ = value;
        todo!()
    }

    /// Copies a slice into the allocator.
    pub fn alloc_slice_copy<T: Copy>(&self, src: &[T]) -> BumpRef<'_, [T]> {
        let _ = src;
        todo!()
    }

    /// Copies a string into the allocator.
    pub fn alloc_str(&self, s: &str) -> BumpRef<'_, str> {
        let _ = s;
        todo!()
    }

    /// Builds a slice from an iterator of known length.
    ///
    /// # Panics
    /// If the iterator yields a different number of items than it reported,
    /// or if `T` needs dropping.
    pub fn alloc_slice_fill_iter<T, I>(&self, iter: I) -> BumpRef<'_, [T]>
    where
        I: IntoIterator<Item = T>,
        I::IntoIter: ExactSizeIterator,
    {
        let _ = iter;
        todo!()
    }

    /// Frees everything except the largest chunk, which is reused.
    pub fn reset(&mut self) {
        todo!()
    }
}

/// A unique reference to a value inside a [`Bump`], usable like `&'a mut T`.
pub struct BumpRef<'a, T: ?Sized> {
    _todo: PhantomData<&'a mut T>,
}

impl<'a, T: ?Sized> BumpRef<'a, T> {
    /// Turns this into a plain `&'a mut T`.
    #[must_use]
    pub fn into_mut(self) -> &'a mut T {
        todo!()
    }
}

impl<T: ?Sized> Deref for BumpRef<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T: ?Sized> DerefMut for BumpRef<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        todo!()
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for BumpRef<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}
