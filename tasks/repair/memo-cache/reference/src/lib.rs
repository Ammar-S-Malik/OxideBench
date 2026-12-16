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
        let compute = &self.compute;
        let misses = &mut self.misses;
        self.cache.entry(key).or_insert_with(|| {
            *misses += 1;
            compute(key)
        })
    }

    /// Values for every key, in the same order (duplicates allowed).
    pub fn get_many(&mut self, keys: &[u64]) -> Vec<&str> {
        for &k in keys {
            self.get(k);
        }
        keys.iter().map(|k| self.cache[k].as_str()).collect()
    }

    /// The longer of the two values; `a`'s value if they are the same length.
    pub fn longest(&mut self, a: u64, b: u64) -> &str {
        self.get(a);
        self.get(b);
        let (x, y) = (&self.cache[&a], &self.cache[&b]);
        if y.len() > x.len() { y } else { x }
    }
}
