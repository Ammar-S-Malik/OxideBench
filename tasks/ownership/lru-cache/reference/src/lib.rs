//! A least-recently-used cache without `unsafe`, `Rc` or `RefCell`.

use std::collections::HashMap;
use std::hash::Hash;

const NIL: usize = usize::MAX;

struct Node<K, V> {
    key: K,
    value: V,
    prev: usize,
    next: usize,
}

/// Keeps at most `capacity` entries; adding past that evicts the entry used
/// least recently.
pub struct LruCache<K, V> {
    capacity: usize,
    map: HashMap<K, usize>,
    nodes: Vec<Node<K, V>>,
    /// Most recently used.
    head: usize,
    /// Least recently used.
    tail: usize,
}

impl<K: Hash + Eq + Clone, V> LruCache<K, V> {
    /// # Panics
    /// If `capacity` is 0.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        assert!(capacity > 0, "capacity must be at least 1");
        Self {
            capacity,
            map: HashMap::with_capacity(capacity),
            nodes: Vec::with_capacity(capacity),
            head: NIL,
            tail: NIL,
        }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.capacity
    }

    fn unlink(&mut self, i: usize) {
        let (prev, next) = (self.nodes[i].prev, self.nodes[i].next);
        if prev == NIL {
            self.head = next;
        } else {
            self.nodes[prev].next = next;
        }
        if next == NIL {
            self.tail = prev;
        } else {
            self.nodes[next].prev = prev;
        }
    }

    fn push_front(&mut self, i: usize) {
        self.nodes[i].prev = NIL;
        self.nodes[i].next = self.head;
        if self.head == NIL {
            self.tail = i;
        } else {
            self.nodes[self.head].prev = i;
        }
        self.head = i;
    }

    fn touch(&mut self, i: usize) {
        if self.head != i {
            self.unlink(i);
            self.push_front(i);
        }
    }

    /// Removes node `i` by swapping the last node into its slot.
    fn take(&mut self, i: usize) -> (K, V) {
        self.unlink(i);
        let last = self.nodes.len() - 1;
        if i != last {
            // The last node moves to slot `i`: fix its neighbours and map entry.
            let (prev, next) = (self.nodes[last].prev, self.nodes[last].next);
            if prev == NIL {
                self.head = i;
            } else {
                self.nodes[prev].next = i;
            }
            if next == NIL {
                self.tail = i;
            } else {
                self.nodes[next].prev = i;
            }
            if let Some(slot) = self.map.get_mut(&self.nodes[last].key) {
                *slot = i;
            }
        }
        let node = self.nodes.swap_remove(i);
        self.map.remove(&node.key);
        (node.key, node.value)
    }

    /// Looks up a key and marks it most recently used.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let i = *self.map.get(key)?;
        self.touch(i);
        Some(&self.nodes[i].value)
    }

    /// Like [`get`](Self::get), but mutable.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let i = *self.map.get(key)?;
        self.touch(i);
        Some(&mut self.nodes[i].value)
    }

    /// Looks up a key without changing the order.
    #[must_use]
    pub fn peek(&self, key: &K) -> Option<&V> {
        self.map.get(key).map(|&i| &self.nodes[i].value)
    }

    /// Inserts or replaces a value and marks it most recently used. Returns
    /// the entry it displaced: the old value under the same key, or else the
    /// least recently used entry if the cache was full.
    pub fn put(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(&i) = self.map.get(&key) {
            let old = std::mem::replace(&mut self.nodes[i].value, value);
            self.touch(i);
            return Some((key, old));
        }
        let evicted = (self.nodes.len() == self.capacity).then(|| self.take(self.tail));
        let i = self.nodes.len();
        self.nodes.push(Node {
            key: key.clone(),
            value,
            prev: NIL,
            next: NIL,
        });
        self.map.insert(key, i);
        self.push_front(i);
        evicted
    }

    /// Returns the value for `key`, inserting `make()` first if it is
    /// missing (which may evict). Marks it most recently used either way.
    pub fn get_or_insert_with<F: FnOnce() -> V>(&mut self, key: K, make: F) -> &mut V {
        let i = if let Some(&i) = self.map.get(&key) {
            self.touch(i);
            i
        } else {
            self.put(key, make());
            // The new entry is now the most recently used one.
            self.head
        };
        &mut self.nodes[i].value
    }

    pub fn remove(&mut self, key: &K) -> Option<V> {
        let i = *self.map.get(key)?;
        Some(self.take(i).1)
    }

    /// Entries from most to least recently used.
    pub fn iter(&self) -> impl Iterator<Item = (&K, &V)> + '_ {
        let mut i = self.head;
        std::iter::from_fn(move || {
            if i == NIL {
                return None;
            }
            let node = &self.nodes[i];
            i = node.next;
            Some((&node.key, &node.value))
        })
    }

    /// Changes the capacity, evicting least recently used entries as
    /// needed, and returns them, least recent first.
    ///
    /// # Panics
    /// If `capacity` is 0.
    pub fn resize(&mut self, capacity: usize) -> Vec<(K, V)> {
        assert!(capacity > 0, "capacity must be at least 1");
        self.capacity = capacity;
        let mut out = Vec::new();
        while self.nodes.len() > capacity {
            out.push(self.take(self.tail));
        }
        out
    }
}
