//! A key-value store owned by one tokio task (an actor) and used through
//! cheap, cloneable handles.

use std::collections::HashMap;
use std::fmt;

use tokio::sync::{mpsc, oneshot, watch};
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

type Job = Box<dyn FnOnce(&mut State) + Send>;

enum Msg {
    Run(Job),
    Shutdown(oneshot::Sender<()>),
}

struct State {
    map: Map,
    watchers: HashMap<String, watch::Sender<Option<String>>>,
}

impl State {
    fn notify(&mut self, key: &str) {
        if let Some(tx) = self.watchers.get(key) {
            let v = self.map.get(key).cloned();
            tx.send_replace(v);
        }
    }
}

/// A handle to the store. Clones talk to the same store; the store stops
/// when every handle is dropped or `shutdown` is called.
#[derive(Clone)]
pub struct StoreHandle {
    tx: mpsc::Sender<Msg>,
}

/// Starts the store on the current tokio runtime with a queue of
/// `capacity` requests. The join handle yields the final contents.
///
/// # Panics
/// If `capacity` is 0 or there is no tokio runtime.
#[must_use]
pub fn spawn_store(initial: Map, capacity: usize) -> (StoreHandle, JoinHandle<Map>) {
    let (tx, mut rx) = mpsc::channel::<Msg>(capacity);
    let task = tokio::spawn(async move {
        let mut state = State {
            map: initial,
            watchers: HashMap::new(),
        };
        while let Some(msg) = rx.recv().await {
            match msg {
                Msg::Run(job) => job(&mut state),
                Msg::Shutdown(done) => {
                    rx.close();
                    let _ = done.send(());
                    break;
                }
            }
        }
        state.map
    });
    (StoreHandle { tx }, task)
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
        self.run(move |state| {
            let before = state.map.clone();
            let r = f(&mut state.map);
            let changed: Vec<String> = state
                .map
                .iter()
                .filter(|(k, v)| before.get(*k) != Some(*v))
                .map(|(k, _)| k.clone())
                .chain(
                    before
                        .keys()
                        .filter(|k| !state.map.contains_key(*k))
                        .cloned(),
                )
                .collect();
            for k in changed {
                state.notify(&k);
            }
            r
        })
        .await
    }

    async fn run<R, F>(&self, f: F) -> Result<R, StoreError>
    where
        F: FnOnce(&mut State) -> R + Send + 'static,
        R: Send + 'static,
    {
        let (reply, answer) = oneshot::channel();
        let job: Job = Box::new(move |state| {
            let _ = reply.send(f(state));
        });
        self.tx
            .send(Msg::Run(job))
            .await
            .map_err(|_| StoreError::Closed)?;
        answer.await.map_err(|_| StoreError::Closed)
    }

    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn get(&self, key: &str) -> Result<Option<String>, StoreError> {
        let key = key.to_string();
        self.run(move |s| s.map.get(&key).cloned()).await
    }

    /// Sets `key` and returns the previous value.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn set(&self, key: &str, value: &str) -> Result<Option<String>, StoreError> {
        let (key, value) = (key.to_string(), value.to_string());
        self.run(move |s| {
            let old = s.map.insert(key.clone(), value);
            s.notify(&key);
            old
        })
        .await
    }

    /// Removes `key` and returns its value.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn remove(&self, key: &str) -> Result<Option<String>, StoreError> {
        let key = key.to_string();
        self.run(move |s| {
            let old = s.map.remove(&key);
            if old.is_some() {
                s.notify(&key);
            }
            old
        })
        .await
    }

    /// Adds `by` to the integer stored at `key` (missing counts as 0) and
    /// returns the new value.
    ///
    /// # Errors
    /// `NotANumber` (leaving the value alone) or `Closed`.
    pub async fn incr(&self, key: &str, by: i64) -> Result<i64, StoreError> {
        let key = key.to_string();
        self.run(move |s| {
            let cur = match s.map.get(&key) {
                None => 0,
                Some(v) => v
                    .parse::<i64>()
                    .map_err(|_| StoreError::NotANumber(v.clone()))?,
            };
            let new = cur + by;
            s.map.insert(key.clone(), new.to_string());
            s.notify(&key);
            Ok(new)
        })
        .await?
    }

    /// A receiver that always holds the current value of `key` and sees
    /// every later change.
    ///
    /// # Errors
    /// `Closed` if the store has stopped.
    pub async fn watch(&self, key: &str) -> Result<watch::Receiver<Option<String>>, StoreError> {
        let key = key.to_string();
        self.run(move |s| {
            let current = s.map.get(&key).cloned();
            s.watchers
                .entry(key)
                .or_insert_with(|| watch::Sender::new(current))
                .subscribe()
        })
        .await
    }

    /// Stops the store after the requests already queued; later requests
    /// fail with `Closed`. Waits until it has stopped.
    ///
    /// # Errors
    /// `Closed` if it had already stopped.
    pub async fn shutdown(&self) -> Result<(), StoreError> {
        let (done, stopped) = oneshot::channel();
        self.tx
            .send(Msg::Shutdown(done))
            .await
            .map_err(|_| StoreError::Closed)?;
        stopped.await.map_err(|_| StoreError::Closed)
    }

    /// Whether the store has stopped.
    #[must_use]
    pub fn is_closed(&self) -> bool {
        self.tx.is_closed()
    }
}
