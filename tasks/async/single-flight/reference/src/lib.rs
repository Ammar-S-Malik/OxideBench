//! An async cache that loads each missing key once, however many tasks ask
//! for it at the same time, and keeps loaded values for a fixed time.

use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tokio::sync::watch;
use tokio::time::Instant;

type Outcome<V> = Option<Result<V, String>>;

enum Slot<V> {
    Ready { value: V, expires: Instant },
    Loading(watch::Receiver<Outcome<V>>),
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Stats {
    /// Calls answered from a stored, unexpired value.
    pub hits: u64,
    /// Calls that waited for another call's load.
    pub joined: u64,
    /// Loader calls made.
    pub loads: u64,
}

struct Shared<V> {
    slots: HashMap<String, Slot<V>>,
    stats: Stats,
}

pub struct Cache<V> {
    ttl: Duration,
    shared: Arc<Mutex<Shared<V>>>,
}

impl<V> Clone for Cache<V> {
    fn clone(&self) -> Self {
        Self {
            ttl: self.ttl,
            shared: Arc::clone(&self.shared),
        }
    }
}

/// Removes the `Loading` slot if the loading call is dropped before it
/// finishes; dropping the sender then tells the waiters.
struct LoadGuard<V> {
    shared: Arc<Mutex<Shared<V>>>,
    key: String,
    tx: Option<watch::Sender<Outcome<V>>>,
}

impl<V> Drop for LoadGuard<V> {
    fn drop(&mut self) {
        if self.tx.is_some() {
            let mut shared = self.shared.lock().unwrap_or_else(PoisonError::into_inner);
            if matches!(shared.slots.get(&self.key), Some(Slot::Loading(_))) {
                shared.slots.remove(&self.key);
            }
        }
    }
}

enum Step<V> {
    Done(Result<V, String>),
    Wait(watch::Receiver<Outcome<V>>),
    Load(watch::Sender<Outcome<V>>),
}

impl<V: Clone + Send + Sync + 'static> Cache<V> {
    #[must_use]
    pub fn new(ttl: Duration) -> Self {
        Self {
            ttl,
            shared: Arc::new(Mutex::new(Shared {
                slots: HashMap::new(),
                stats: Stats::default(),
            })),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Shared<V>> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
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
        let mut load = Some(load);
        loop {
            let step = {
                let mut shared = self.lock();
                let now = Instant::now();
                match shared.slots.get(key) {
                    Some(Slot::Ready { value, expires }) if *expires > now => {
                        let value = value.clone();
                        shared.stats.hits += 1;
                        Step::Done(Ok(value))
                    }
                    Some(Slot::Loading(rx)) => {
                        let rx = rx.clone();
                        shared.stats.joined += 1;
                        Step::Wait(rx)
                    }
                    _ => {
                        let (tx, rx) = watch::channel(None);
                        shared.slots.insert(key.to_string(), Slot::Loading(rx));
                        shared.stats.loads += 1;
                        Step::Load(tx)
                    }
                }
            };
            match step {
                Step::Done(result) => return result,
                Step::Wait(mut rx) => {
                    if let Ok(outcome) = rx.wait_for(Option::is_some).await {
                        return outcome.clone().expect("waited for Some");
                    }
                    // The loading call was dropped: start over.
                }
                Step::Load(tx) => {
                    let mut guard = LoadGuard {
                        shared: Arc::clone(&self.shared),
                        key: key.to_string(),
                        tx: Some(tx),
                    };
                    let result = (load.take().expect("only one load per call"))().await;
                    {
                        let mut shared = self.lock();
                        match &result {
                            Ok(value) => {
                                let expires = Instant::now() + self.ttl;
                                shared.slots.insert(
                                    key.to_string(),
                                    Slot::Ready {
                                        value: value.clone(),
                                        expires,
                                    },
                                );
                            }
                            Err(_) => {
                                shared.slots.remove(key);
                            }
                        }
                    }
                    let tx = guard.tx.take().expect("set above");
                    tx.send_replace(Some(result.clone()));
                    return result;
                }
            }
        }
    }

    /// Drops the stored value for `key` (a load in progress is unaffected).
    pub fn invalidate(&self, key: &str) {
        let mut shared = self.lock();
        if matches!(shared.slots.get(key), Some(Slot::Ready { .. })) {
            shared.slots.remove(key);
        }
    }

    /// The number of stored values that haven't expired.
    #[must_use]
    pub fn len(&self) -> usize {
        let now = Instant::now();
        self.lock()
            .slots
            .values()
            .filter(|s| matches!(s, Slot::Ready { expires, .. } if *expires > now))
            .count()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use]
    pub fn stats(&self) -> Stats {
        self.lock().stats
    }
}
