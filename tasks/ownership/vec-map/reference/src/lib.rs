//! A small map stored as a vector of pairs.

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

    fn position(&self, key: &K) -> Option<usize> {
        self.entries.iter().position(|(k, _)| k == key)
    }

    /// Appends a pair and returns its value.
    fn push(&mut self, key: K, value: V) -> &mut V {
        self.entries.push((key, value));
        let last = self.entries.len() - 1;
        &mut self.entries[last].1
    }

    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        if let Some(i) = self.position(&key) {
            Some(std::mem::replace(&mut self.entries[i].1, value))
        } else {
            self.entries.push((key, value));
            None
        }
    }

    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.iter().find(|(k, _)| k == key).map(|(_, v)| v)
    }

    pub fn get_mut(&mut self, key: &K) -> Option<&mut V> {
        self.entries
            .iter_mut()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v)
    }

    pub fn get_or_insert_with(&mut self, key: K, f: impl FnOnce() -> V) -> &mut V {
        match self.position(&key) {
            Some(i) => &mut self.entries[i].1,
            None => self.push(key, f()),
        }
    }

    pub fn find_or_insert(&mut self, pred: impl Fn(&K) -> bool, key: K, value: V) -> &mut V {
        match self.entries.iter().position(|(k, _)| pred(k)) {
            Some(i) => &mut self.entries[i].1,
            None => self.push(key, value),
        }
    }

    pub fn get_two_mut(&mut self, a: &K, b: &K) -> Option<(&mut V, &mut V)> {
        let (i, j) = (self.position(a)?, self.position(b)?);
        if i == j {
            return None;
        }
        let (lo, hi) = (i.min(j), i.max(j));
        let (left, right) = self.entries.split_at_mut(hi);
        let (x, y) = (&mut left[lo].1, &mut right[0].1);
        Some(if i < j { (x, y) } else { (y, x) })
    }

    pub fn longest_mut(&mut self) -> Option<&mut V>
    where
        V: AsRef<str>,
    {
        let mut best: Option<(usize, usize)> = None;
        for (i, (_, v)) in self.entries.iter().enumerate() {
            let n = v.as_ref().chars().count();
            if best.is_none_or(|(_, m)| n > m) {
                best = Some((i, n));
            }
        }
        best.map(|(i, _)| &mut self.entries[i].1)
    }

    pub fn remove_where(&mut self, mut pred: impl FnMut(&K, &mut V) -> bool) -> Vec<(K, V)> {
        self.entries.extract_if(.., |(k, v)| pred(k, v)).collect()
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = (&K, &mut V)> {
        self.entries.iter_mut().map(|(k, v)| (&*k, v))
    }
}
