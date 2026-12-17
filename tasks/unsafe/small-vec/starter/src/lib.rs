use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

/// A vector that stores up to `N` values inline before using the heap.
pub struct SmallVec<T, const N: usize> {
    _todo: PhantomData<T>,
}

impl<T, const N: usize> SmallVec<T, N> {
    #[must_use]
    pub const fn new() -> Self {
        Self { _todo: PhantomData }
    }

    pub fn push(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub fn spilled(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        todo!()
    }

    pub fn clear(&mut self) {
        todo!()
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
        todo!()
    }
}

impl<T, const N: usize> DerefMut for SmallVec<T, N> {
    fn deref_mut(&mut self) -> &mut [T] {
        todo!()
    }
}
