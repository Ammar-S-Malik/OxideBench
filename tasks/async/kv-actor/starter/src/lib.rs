//! A key-value store owned by one tokio task (an actor) and used through
//! cheap, cloneable handles.

use std::collections::HashMap;
use std::fmt;

use tokio::sync::watch;
use tokio::task::JoinHandle;

pub type Map = HashMap<String, String>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StoreError {
    /// The store has shut down.
    Closed,
    /// `incr` found a value that isn't an `i64`.
    NotANumber(String),
}

impl fmt::Display for StoreError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Closed => f.write_str("store closed"),
            Self::NotANumber(v) => write!(f, "not a number: {v:?}"),
        }
    }
}

impl std::error::Error for StoreError {}

/// A handle to the store. Clones talk to the same store; the store stops
/// when every handle is dropped or `shutdown` is called.
#[derive(Clone)]
pub struct StoreHandle {
    _todo: (),
}

/// Starts the store on the current tokio runtime with a queue of
/// `capacity` requests. The join handle yields the final contents.
///
/// # Panics
/// If `capacity` is 0 or there is no tokio runtime.
#[must_use]
pub fn spawn_store(initial: Map, capacity: usize) -> (StoreHandle, JoinHandle<Map>) {
    let _ = (initial, capacity);
    todo!()
}

impl StoreHandle {
    /// Runs `f` inside the store, with no other request in between, and
    /// returns its result.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn transaction<R, F>(&self, f: F) -> Result<R, StoreError>
    where
        F: FnOnce(&mut Map) -> R + Send + 'static,
        R: Send + 'static,
    {
        let _ = f;
        todo!()
    }

    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn get(&self, key: &str) -> Result<Option<String>, StoreError> {
        let _ = key;
        todo!()
    }

    /// Sets `key` and returns the previous value.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn set(&self, key: &str, value: &str) -> Result<Option<String>, StoreError> {
        let _ = (key, value);
        todo!()
    }

    /// Removes `key` and returns its value.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn remove(&self, key: &str) -> Result<Option<String>, StoreError> {
        let _ = key;
        todo!()
    }

    /// Adds `by` to the integer stored at `key` (missing counts as 0) and
    /// returns the new value.
    ///
    /// # Errors
    /// `NotANumber` (leaving the value alone) or `Closed`.
    pub async fn incr(&self, key: &str, by: i64) -> Result<i64, StoreError> {
        let _ = (key, by);
        todo!()
    }

    /// A receiver that always holds the current value of `key` and sees
    /// every later change.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn watch(&self, key: &str) -> Result<watch::Receiver<Option<String>>, StoreError> {
        let _ = key;
        todo!()
    }

    /// Stops the store after the requests already queued; later requests
    /// fail with `Closed`. Waits until it has stopped.
    ///
    /// # Errors
    /// `Closed` if it had already stopped.
    pub async fn shutdown(&self) -> Result<(), StoreError> {
        todo!()
    }

    /// Whether the store has stopped.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        todo!()
    }
}
