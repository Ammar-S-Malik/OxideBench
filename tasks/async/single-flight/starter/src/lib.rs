//! An async cache that loads each missing key once, however many tasks ask
//! for it at the same time, and keeps loaded values for a fixed time.

use std::future::Future;
use std::marker::PhantomData;
use std::time::Duration;

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Calls answered from a stored, unexpired value.
    pub hits: u64,
    /// Calls that waited for another call's load.
    pub joined: u64,
    /// Loader calls made.
    pub loads: u64,
}

/// Clones share the same stored values and loads.
pub struct Cache<V> {
    // TODO: your state here.
    _value: PhantomData<V>,
}

impl<V> Clone for Cache<V> {
    fn clone(&self) -> Self {
        todo!()
    }
}

impl<V: Clone + Send + Sync + 'static> Cache<V> {
    #[must_use]
    pub fn new(ttl: Duration) -> Self {
        let _ = ttl;
        todo!()
    }

    /// Returns the value for `key`:
    /// - a stored value that hasn't expired, without calling `load`;
    /// - otherwise, if another call is already loading `key`, that call's
    ///   result (its error too), without calling `load`;
    /// - otherwise the result of `load()`. A successful value is stored for
    ///   the cache's TTL; an error is not stored.
    ///
    /// If the call doing the load is dropped before it finishes, the calls
    /// waiting on it start over (one of them loads, with its own loader).
    ///
    /// # Errors
    /// The loader's error.
    pub async fn get_or_load<F, Fut>(&self, key: &str, load: F) -> Result<V, String>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Result<V, String>>,
    {
        let _ = (key, load);
        todo!()
    }

    /// Drops the stored value for `key` (a load in progress is unaffected).
    pub fn invalidate(&self, key: &str) {
        let _ = key;
        todo!()
    }

    /// The number of stored values that haven't expired.
    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use]
    pub fn stats(&self) -> Stats {
        todo!()
    }
}
