use std::marker::PhantomData;

/// A doubly linked list.
pub struct List<T> {
    _todo: PhantomData<T>,
}

impl<T> List<T> {
    #[must_use]
    pub fn new() -> Self {
        Self { _todo: PhantomData }
    }

    pub fn push_front(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn push_back(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn pop_front(&mut self) -> Option<T> {
        todo!()
    }

    pub fn pop_back(&mut self) -> Option<T> {
        todo!()
    }

    #[must_use]
    pub fn front(&self) -> Option<&T> {
        todo!()
    }

    #[must_use]
    pub fn back(&self) -> Option<&T> {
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

    pub fn cursor_front_mut(&mut self) -> CursorMut<'_, T> {
        todo!()
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new()
    }
}

/// A cursor that can edit the list around its position.
pub struct CursorMut<'a, T> {
    _todo: PhantomData<&'a mut T>,
}

impl<T> CursorMut<'_, T> {
    pub fn current(&mut self) -> Option<&mut T> {
        todo!()
    }

    #[must_use]
    pub fn index(&self) -> Option<usize> {
        todo!()
    }

    pub fn move_next(&mut self) {
        todo!()
    }

    pub fn move_prev(&mut self) {
        todo!()
    }

    pub fn insert_after(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn insert_before(&mut self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn remove_current(&mut self) -> Option<T> {
        todo!()
    }
}
