# Bounded-concurrency map with tokio

Implement the three functions in `src/lib.rs`. Each runs an async function
over a list of items with at most `limit` calls in flight at once, spawning
each call's future as a tokio task. You may use `tokio` (already a
dependency, with the `macros`, `rt`, `sync` and `time` features) and the
standard library, nothing else, and no `unsafe`. Keep the signatures.

- `buffered_map(items, limit, f)` returns every output in the order of
  `items`, whatever order they finish in. It calls `f` lazily: only when a
  slot is free, in item order, so at most `limit` futures exist at a time.
  As soon as one call finishes, the next one starts.
- `try_buffered_map` is the same for calls that return `Result`. On the
  first error, in the order calls finish, it returns that error right away,
  starts nothing new, and cancels every call still running (so their
  futures are dropped soon after it returns, without finishing).
- `buffered_map_timeout(items, limit, each, f)` gives each call at most
  `each` to finish; a call that takes longer yields `None` and is cancelled,
  freeing its slot.
- All three panic, with a message containing `limit`, if `limit` is 0. If a
  call panics, the function panics with the same payload.
