use std::marker::PhantomData;

/// Allocates values that live as long as the arena.
pub struct Arena<T> {
    _todo: PhantomData<T>,
}

impl<T> Arena<T> {
    #[must_use]
    pub fn new() -> Self {
        Self { _todo: PhantomData }
    }

    pub fn alloc(&self, value: T) -> &T {
        let _ = value;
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

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        std::iter::empty()
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        todo!()
    }
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}
