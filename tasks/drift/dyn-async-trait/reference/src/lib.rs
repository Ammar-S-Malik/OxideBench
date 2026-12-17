//! A key-value storage trait whose implementors write plain `async fn`s,
//! plus a dyn-compatible version for when the store is chosen at run time.

use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Mutex, PoisonError};

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Implement this with `async fn`. Every returned future is `Send`.
pub trait Storage: Send + Sync {
    fn get(&self, key: &str) -> impl Future<Output = Option<Vec<u8>>> + Send;
    fn put(&self, key: &str, value: Vec<u8>) -> impl Future<Output = ()> + Send;
    /// Returns whether the key existed.
    fn delete(&self, key: &str) -> impl Future<Output = bool> + Send;

    /// The value, or `default` if the key is missing.
    fn get_or(&self, key: &str, default: Vec<u8>) -> impl Future<Output = Vec<u8>> + Send {
        async move { self.get(key).await.unwrap_or(default) }
    }
}

/// The dyn-compatible form of [`Storage`]. Every `Storage` is a
/// `DynStorage`, so stores can be kept as `Box<dyn DynStorage>`.
pub trait DynStorage: Send + Sync {
    fn get_boxed<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<Vec<u8>>>;
    fn put_boxed<'a>(&'a self, key: &'a str, value: Vec<u8>) -> BoxFuture<'a, ()>;
    fn delete_boxed<'a>(&'a self, key: &'a str) -> BoxFuture<'a, bool>;
}

impl<T: Storage> DynStorage for T {
    fn get_boxed<'a>(&'a self, key: &'a str) -> BoxFuture<'a, Option<Vec<u8>>> {
        Box::pin(self.get(key))
    }
    fn put_boxed<'a>(&'a self, key: &'a str, value: Vec<u8>) -> BoxFuture<'a, ()> {
        Box::pin(self.put(key, value))
    }
    fn delete_boxed<'a>(&'a self, key: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(self.delete(key))
    }
}

/// A boxed store can be used wherever a generic `Storage` is expected.
impl Storage for Box<dyn DynStorage> {
    async fn get(&self, key: &str) -> Option<Vec<u8>> {
        (**self).get_boxed(key).await
    }
    async fn put(&self, key: &str, value: Vec<u8>) {
        (**self).put_boxed(key, value).await;
    }
    async fn delete(&self, key: &str) -> bool {
        (**self).delete_boxed(key).await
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
    async fn get(&self, key: &str) -> Option<Vec<u8>> {
        self.map
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .get(key)
            .cloned()
    }
    async fn put(&self, key: &str, value: Vec<u8>) {
        self.map
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(key.to_string(), value);
    }
    async fn delete(&self, key: &str) -> bool {
        self.map
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .remove(key)
            .is_some()
    }
}

/// Stores every key under `prefix` in an inner store.
pub struct Prefixed<S> {
    pub inner: S,
    pub prefix: String,
}

impl<S: Storage> Storage for Prefixed<S> {
    async fn get(&self, key: &str) -> Option<Vec<u8>> {
        self.inner.get(&format!("{}{key}", self.prefix)).await
    }
    async fn put(&self, key: &str, value: Vec<u8>) {
        self.inner
            .put(&format!("{}{key}", self.prefix), value)
            .await;
    }
    async fn delete(&self, key: &str) -> bool {
        self.inner.delete(&format!("{}{key}", self.prefix)).await
    }
}

/// Copies `key` from one store to another; false if it was missing.
pub async fn copy_key<A: Storage, B: Storage>(from: &A, to: &B, key: &str) -> bool {
    match from.get(key).await {
        Some(v) => {
            to.put(key, v).await;
            true
        }
        None => false,
    }
}

/// Sum of the lengths of `key`'s value in every store that has it.
pub async fn total_size(stores: &[Box<dyn DynStorage>], key: &str) -> usize {
    let mut total = 0;
    for s in stores {
        total += s.get_boxed(key).await.map_or(0, |v| v.len());
    }
    total
}
