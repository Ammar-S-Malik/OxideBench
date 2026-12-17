# Port a storage trait to `async fn`, keeping `dyn` support

`src/lib.rs` defines a `Storage` trait from before Rust 1.75: every method
returns a boxed future (`BoxFuture`), which is clumsy to implement and
allocates on every call. Port it so that implementors write plain
`async fn`s:

```rust
impl Storage for MyStore {
    async fn get(&self, key: &str) -> Option<Vec<u8>> { /* ... */ }
    async fn put(&self, key: &str, value: Vec<u8>) { /* ... */ }
    async fn delete(&self, key: &str) -> bool { /* ... */ }
}
```

Requirements:

- The futures returned by every `Storage` method, including the provided
  `get_or`, must be `Send`, also when called from generic code over any
  `S: Storage`, so work can move between threads.
- A trait with `async fn` can't be used as `dyn Storage`, so add a
  dyn-compatible trait `DynStorage: Send + Sync` with methods `get_boxed`,
  `put_boxed` and `delete_boxed` that take the same arguments and return
  `BoxFuture`s, implemented automatically for every `Storage`. Also make
  `Box<dyn DynStorage>` itself implement `Storage`, so boxed stores can be
  passed to generic code.
- Port `MemStorage` and `Prefixed<S>` to `async fn`. Make `copy_key`
  generic (`copy_key<A: Storage, B: Storage>(from: &A, to: &B, key)`), and
  make `total_size` take `&[Box<dyn DynStorage>]`. Behaviour doesn't change.

Standard library only, no extra crates (no `async-trait`), no `unsafe`.
