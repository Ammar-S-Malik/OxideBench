# Fetch everything, a few at a time (tokio)

Implement `fetch_all` in `src/lib.rs`:

```rust
pub async fn fetch_all<F, Fut, T>(
    ids: Vec<u32>,
    limit: usize,
    per_call: Duration,
    fetch: F,
) -> Vec<Result<T, FetchError>>
```

- Calls `fetch(id)` once for every id and returns one result per id, **in the
  same order as `ids`**.
- At most `limit` calls are in flight at any moment. A `limit` of 0 means 1.
- Calls run concurrently, up to the limit: the next call starts as soon as a
  slot frees up, not when a whole batch finishes.
- A call that takes longer than `per_call` is cancelled and gives
  `Err(FetchError::Timeout)`.
- A call that panics gives `Err(FetchError::Panicked)` instead of crashing
  `fetch_all`; the other calls carry on.
- An error returned by `fetch` itself is passed through unchanged.

Use tokio (already in `Cargo.toml` with the features you need). Don't add other
crates or change `Cargo.toml`. No `unsafe`.
