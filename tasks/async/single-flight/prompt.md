# A single-flight async cache

Implement `Cache<V>` in `src/lib.rs`, an async cache for tokio programs. Keep
every public name and signature; add private fields, types and impls as you
need. You may use tokio (features `macros`, `rt`, `sync`, `time` are
available) and the standard library; no `unsafe`, no other crates.

Requirements:

- `get_or_load(key, load)` behaves as its doc comment says. At most one load
  per key runs at a time: while one is in flight, other callers for that key
  wait for it and get a clone of its result (`Ok` or `Err`), and their own
  loaders are never called. Different keys load independently and at the
  same time.
- Stored values expire `ttl` after their load finished: a value is usable
  while `now < loaded_at + ttl`. Use `tokio::time::Instant` so that tests
  with paused time work.
- If the caller doing a load is dropped (for example its task is aborted)
  before the loader finishes, nothing is stored and the callers that were
  waiting must not hang: they start over, and the first of them runs its own
  loader.
- `Stats`: `hits` counts calls answered from a stored value, `joined` counts
  calls that waited for someone else's load, `loads` counts loader calls.
- `len` counts stored values that haven't expired; `invalidate` removes a
  stored value. Clones of a `Cache` share everything.
- `Cache<V>` and the future returned by `get_or_load` must be `Send` when the
  loader's future is, so they can be used inside `tokio::spawn`. Don't hold a
  `std::sync::Mutex` guard across an `.await`.
