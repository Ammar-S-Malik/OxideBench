use std::collections::HashMap;

/// Caches the results of an expensive function.
pub struct Memo<F> {
    cache: HashMap<u64, String>,
    compute: F,
    /// How many times `compute` has been called.
    pub misses: u32,
}

impl<F: Fn(u64) -> String> Memo<F> {
    pub fn new(compute: F) -> Self {
        Self {
            cache: HashMap::new(),
            compute,
            misses: 0,
        }
    }

    /// The value for `key`, computing and caching it on first use.
    pub fn get(&mut self, key: u64) -> &str {
        if let Some(v) = self.cache.get(&key) {
            return v;
        }
        self.misses += 1;
        let v = (self.compute)(key);
        self.cache.insert(key, v);
        self.cache.get(&key).unwrap()
    }

    /// Values for every key, in the same order (duplicates allowed).
    pub fn get_many(&mut self, keys: &[u64]) -> Vec<&str> {
        let mut out = Vec::new();
        for &k in keys {
            out.push(self.get(k));
        }
        out
    }

    /// The longer of the two values; `a`'s value if they are the same length.
    pub fn longest(&mut self, a: u64, b: u64) -> &str {
        let x = self.get(a);
        let y = self.get(b);
        if y.len() > x.len() { y } else { x }
    }
}
