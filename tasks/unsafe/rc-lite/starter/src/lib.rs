use std::marker::PhantomData;
use std::ops::Deref;

/// A single-threaded reference-counted pointer.
pub struct Rc<T> {
    _todo: PhantomData<T>,
}

/// A non-owning handle to an [`Rc`] allocation.
pub struct Weak<T> {
    _todo: PhantomData<T>,
}

impl<T> Rc<T> {
    pub fn new(value: T) -> Self {
        let _ = value;
        todo!()
    }

    #[must_use]
    pub fn strong_count(this: &Self) -> usize {
        let _ = this;
        todo!()
    }

    #[must_use]
    pub fn weak_count(this: &Self) -> usize {
        let _ = this;
        todo!()
    }

    #[must_use]
    pub fn downgrade(this: &Self) -> Weak<T> {
        let _ = this;
        todo!()
    }

    #[must_use]
    pub fn ptr_eq(a: &Self, b: &Self) -> bool {
        let _ = (a, b);
        todo!()
    }

    pub fn get_mut(this: &mut Self) -> Option<&mut T> {
        let _ = this;
        todo!()
    }

    pub fn try_unwrap(this: Self) -> Result<T, Self> {
        let _ = this;
        todo!()
    }
}

impl<T: Clone> Rc<T> {
    pub fn make_mut(this: &mut Self) -> &mut T {
        let _ = this;
        todo!()
    }
}

impl<T> Clone for Rc<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}

impl<T> Deref for Rc<T> {
    type Target = T;

    fn deref(&self) -> &T {
        todo!()
    }
}

impl<T> Weak<T> {
    #[must_use]
    pub const fn new() -> Self {
        Self { _todo: PhantomData }
    }

    #[must_use]
    pub fn upgrade(&self) -> Option<Rc<T>> {
        todo!()
    }

    #[must_use]
    pub fn strong_count(&self) -> usize {
        todo!()
    }
}

impl<T> Default for Weak<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Weak<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}
