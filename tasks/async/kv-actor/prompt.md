# A key-value store actor

Implement `src/lib.rs`: a string-to-string map owned by a single tokio task
(an actor) and used through `StoreHandle`s. Use tokio (already a
dependency) and the standard library; no `unsafe`. Keep every public name
and signature; replace the placeholder field.

- `spawn_store(initial, capacity)` spawns the actor on the current runtime
  and returns a handle and the task's `JoinHandle`, which yields the final
  map when the actor stops. Requests queue in a bounded channel of
  `capacity`; senders wait when it is full.
- `StoreHandle` is `Clone + Send + Sync`. The actor handles one request at a
  time, in arrival order, and stops when every handle has been dropped, when
  `shutdown` is called, or when a transaction panics.
- `get`, `set` (returns the old value) and `remove` (returns the removed
  value) behave like `HashMap`'s.
- `incr(key, by)` parses the value as `i64` (a missing key counts as 0),
  stores the sum as a string and returns it. A value that isn't an `i64`
  gives `NotANumber(value)` and is left unchanged.
- `transaction(f)` runs `f(&mut map)` inside the actor with no other
  request in between and returns its result.
- `watch(key)` returns a `tokio::sync::watch::Receiver` whose current value
  is the key's value (or `None`) and which is updated after every request
  that changes that key's value, including through `transaction`. Requests
  that don't change a value (reads, removing a missing key) must not
  notify. Several watchers of one key all see the changes.
- `shutdown()` lets the requests already queued finish, then stops the
  actor and returns once it has stopped. After that every request, and a
  second `shutdown`, fails with `StoreError::Closed`; so do requests whose
  actor stopped while they waited. `is_closed()` reports whether the actor
  has stopped receiving requests.
