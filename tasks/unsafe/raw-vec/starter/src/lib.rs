use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};

/// A growable array that manages its own allocation.
pub struct MyVec<T> {
    _todo: PhantomData<T>,
}

impl<T> MyVec<T> {
    #[must_use]
    pub const fn new() -> Self {
        Self { _todo: PhantomData }
    }

    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let _ = capacity;
        todo!()
    }

    pub fn push(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    pub fn insert(&mut self, index: usize, value: T) {
        let _ = (index, value);
        todo!()
    }

    pub fn remove(&mut self, index: usize) -> T {
        let _ = index;
        todo!()
    }

    pub fn truncate(&mut self, len: usize) {
        let _ = len;
        todo!()
    }

    pub fn clear(&mut self) {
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
    pub fn capacity(&self) -> usize {
        todo!()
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
        todo!()
    }
}

impl<T> DerefMut for MyVec<T> {
    fn deref_mut(&mut self) -> &mut [T] {
        todo!()
    }
}

/// Owning iterator returned by `MyVec::into_iter`.
pub struct IntoIter<T> {
    _todo: PhantomData<T>,
}

impl<T> Iterator for IntoIter<T> {
    type Item = T;

    fn next(&mut self) -> Option<T> {
        todo!()
    }
}

impl<T> IntoIterator for MyVec<T> {
    type Item = T;
    type IntoIter = IntoIter<T>;

    fn into_iter(self) -> IntoIter<T> {
        todo!()
    }
}
