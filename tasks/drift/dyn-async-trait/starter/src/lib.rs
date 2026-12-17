//! A key-value storage trait, written before Rust had `async fn` in traits:
//! every method returns a boxed future.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Mutex, PoisonError};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait Storage: Send + Sync {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<Vec<u8>>>;
    fn put<'a>(&'a self, key: &'a str, value: Vec<u8>) -> BoxFuture<'a, ()>;
    /// Returns whether the key existed.
    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, bool>;

    /// The value, or `default` if the key is missing.
    fn get_or<'a>(&'a self, key: &'a str, default: Vec<u8>) -> BoxFuture<'a, Vec<u8>> {
        Box::pin(async move { self.get(key).await.unwrap_or(default) })
    }
}

/// An in-memory store.
#[derive(Default)]
pub struct MemStorage {
    map: Mutex<HashMap<String, Vec<u8>>>,
}

impl MemStorage {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.map
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .len()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

impl Storage for MemStorage {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<Vec<u8>>> {
        Box::pin(async move {
            self.map
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .get(key)
                .cloned()
        })
    }
    fn put<'a>(&'a self, key: &'a str, value: Vec<u8>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.map
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .insert(key.to_string(), value);
        })
    }
    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            self.map
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .remove(key)
                .is_some()
        })
    }
}

/// Stores every key under `prefix` in an inner store.
pub struct Prefixed<S> {
    pub inner: S,
    pub prefix: String,
}

impl<S: Storage> Storage for Prefixed<S> {
    fn get<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<Vec<u8>>> {
        Box::pin(async move { self.inner.get(&format!("{}{key}", self.prefix)).await })
    }
    fn put<'a>(&'a self, key: &'a str, value: Vec<u8>) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            self.inner
                .put(&format!("{}{key}", self.prefix), value)
                .await;
        })
    }
    fn delete<'a>(&'a self, key: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async move { self.inner.delete(&format!("{}{key}", self.prefix)).await })
    }
}

/// Copies `key` from one store to another; false if it was missing.
pub async fn copy_key(from: &dyn Storage, to: &dyn Storage, key: &str) -> bool {
    match from.get(key).await {
        Some(v) => {
            to.put(key, v).await;
            true
        }
        None => false,
    }
}

/// Sum of the lengths of `key`'s value in every store that has it.
pub async fn total_size(stores: &[Box<dyn Storage>], key: &str) -> usize {
    let mut total = 0;
    for s in stores {
        total += s.get(key).await.map_or(0, |v| v.len());
    }
    total
}
