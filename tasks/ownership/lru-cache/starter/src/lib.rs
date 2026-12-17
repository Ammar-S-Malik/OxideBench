//! A least-recently-used cache without `unsafe`, `Rc` or `RefCell`.

use std::hash::Hash;
use std::marker::PhantomData;

/// Keeps at most `capacity` entries; adding past that evicts the entry used
/// least recently.
pub struct LruCache<K, V> {
    _todo: PhantomData<(K, V)>,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// # Panics
    /// If `capacity` is 0.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        let _ = capacity;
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

    /// Looks up a key and marks it most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let _ = key;
        todo!()
    }

    /// Like [`get`](Self::get), but mutable.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let _ = key;
        todo!()
    }

    /// Looks up a key without changing the order.
    #[must_use]
    pub fn peek(&self, key: &K) -> Option<&V> {
        let _ = key;
        todo!()
    }

    /// Inserts or replaces a value and marks it most recently used. Returns
    /// the entry it displaced: the old value under the same key, or else the
    /// least recently used entry if the cache was full.
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        let _ = (key, value);
        todo!()
    }

    /// Returns the value for `key`, inserting `make()` first if it is
    /// missing (which may evict). Marks it most recently used either way.
    pub fn get_or_insert_with<F: FnOnce() -> V>(&mut self, key: K, make: F) -> &mut V {
        let _ = (key, make);
        todo!()
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let _ = key;
        todo!()
    }

    /// Entries from most to least recently used.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        std::iter::from_fn(|| todo!())
    }

    /// Changes the capacity, evicting least recently used entries as
    /// needed, and returns them, least recent first.
    ///
    /// # Panics
    /// If `capacity` is 0.
    pub fn resize(&mut self, capacity: usize) -> Vec<(K, V)> {
        let _ = capacity;
        todo!()
    }
}
