/// A map stored as a vector of pairs, in insertion order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VecMap<K, V> {
    entries: Vec<(K, V)>,
}

impl<K, V> Default for VecMap<K, V> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<K: PartialEq, V> VecMap<K, V> {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let _ = (key, value);
        todo!()
    }

    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        let _ = key;
        todo!()
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        let _ = key;
        todo!()
    }

    pub fn get_or_insert_with(&mut self, key: K, f: impl FnOnce() -> V) -> &mut V {
        let _ = (key, f);
        todo!()
    }

    pub fn find_or_insert(&mut self, pred: impl Fn(&K) -> bool, key: K, value: V) -> &mut V {
        let _ = (pred, key, value);
        todo!()
    }

    pub fn get_two_mut(&mut self, a: &K, b: &K) -> Option<(&mut V, &mut V)> {
        let _ = (a, b);
        todo!()
    }

    pub fn longest_mut(&mut self) -> Option<&mut V>
    where
        V: AsRef<str>,
    {
        todo!()
    }

    pub fn remove_where(&mut self, pred: impl FnMut(&K, &mut V) -> bool) -> Vec<(K, V)> {
        let _ = pred;
        todo!()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        std::iter::empty()
    }
}
