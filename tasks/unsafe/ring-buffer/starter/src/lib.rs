use std::marker::PhantomData;

/// A FIFO queue holding at most `N` values inline.
pub struct RingBuffer<T, const N: usize> {
    _todo: PhantomData<T>,
}

impl<T, const N: usize> RingBuffer<T, N> {
    #[must_use]
    pub const fn new() -> Self {
        todo!()
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        let _ = value;
        todo!()
    }

    pub fn push_overwrite(&mut self, value: T) -> Option<T> {
        let _ = value;
        todo!()
    }

    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    #[must_use]
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        std::iter::empty()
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
    pub fn is_full(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub const fn capacity(&self) -> usize {
        N
    }

    pub fn clear(&mut self) {
        todo!()
    }
}
