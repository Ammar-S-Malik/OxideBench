# An LRU cache in safe Rust

Implement `LruCache<K, V>` in `src/lib.rs`: a cache holding at most
`capacity` entries that evicts the least recently used entry when a new one
doesn't fit. Every operation except `iter` and `resize` must take O(1)
average time, so keep the recency order in a linked structure plus a
`HashMap` index. Use only safe Rust: no `unsafe`, `Rc`, `RefCell`, `Cell` or
raw pointers (indexes into a `Vec` are fine). Standard library only, no extra
crates. Keep every public name and signature; add any private fields and
helpers you need.

- `new(capacity)` panics, with a message containing `capacity`, if
  `capacity` is 0.
- `get` and `get_mut` mark the entry most recently used; `peek` doesn't.
- `put` inserts or replaces and marks the entry most recently used. It
  returns what it displaced: `(key, old value)` when the key was present,
  else the evicted least recently used entry when the cache was full, else
  `None`.
- `get_or_insert_with(key, make)` returns the value for `key`, calling
  `make` only if the key is missing (and evicting if needed). It marks the
  entry most recently used either way.
- `remove` removes an entry and returns its value.
- `iter` yields `(&K, &V)` from most to least recently used.
- `resize(capacity)` changes the capacity (panicking on 0) and returns the
  entries it had to evict, least recently used first.
