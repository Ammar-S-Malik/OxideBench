//! A generational slot map: stable keys, O(1) insert/remove/lookup, and
//! stale keys that can never reach a value inserted later.

use std::marker::PhantomData;

/// A key into a [`SlotMap`]. Keys from a removed entry never match again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key {
    index: u32,
    generation: u32,
}

pub struct SlotMap<T> {
    _todo: PhantomData<T>,
}

impl<T> Default for SlotMap<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> SlotMap<T> {
    #[must_use]
    pub fn new() -> Self {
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

    /// Number of slots, used or free.
    #[must_use]
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// Inserts a value, reusing the most recently freed slot if any.
    ///
    /// # Panics
    /// If more than `u32::MAX - 1` slots would be needed.
    pub fn insert(&mut self, value: T) -> Key {
        let _ = value;
        todo!()
    }

    #[must_use]
    pub fn contains(&self, key: Key) -> bool {
        let _ = (key.index, key.generation);
        todo!()
    }

    #[must_use]
    pub fn get(&self, key: Key) -> Option<&T> {
        let _ = key;
        todo!()
    }

    pub fn get_mut(&mut self, key: Key) -> Option<&mut T> {
        let _ = key;
        todo!()
    }

    /// Mutable references to two different entries at once. `None` if
    /// either key is stale or both are the same.
    pub fn get2_mut(&mut self, a: Key, b: Key) -> Option<(&mut T, &mut T)> {
        let _ = (a, b);
        todo!()
    }

    pub fn remove(&mut self, key: Key) -> Option<T> {
        let _ = key;
        todo!()
    }

    /// Keeps only the entries for which `keep` returns true.
    pub fn retain(&mut self, keep: impl FnMut(Key, &mut T) -> bool) {
        let _ = keep;
        todo!()
    }

    /// Entries in slot order.
    pub fn iter(&self) -> impl Iterator<Item = (Key, &T)> + '_ {
        std::iter::from_fn(|| todo!())
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (Key, &mut T)> + '_ {
        std::iter::from_fn(|| todo!())
    }

    /// Removes everything; old keys become stale.
    pub fn clear(&mut self) {
        todo!()
    }
}

impl<T: Clone> Clone for SlotMap<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}
