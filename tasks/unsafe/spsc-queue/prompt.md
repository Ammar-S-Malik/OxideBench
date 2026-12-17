# A lock-free single-producer, single-consumer queue

Implement `src/lib.rs`: a bounded queue split into a `Producer` and a
`Consumer` that may live on different threads, using atomics and `unsafe`
code, with no locks. Standard library only. Keep every public name and
signature; replace the placeholder fields with your own. The hidden tests
also run under Miri, which reports undefined behaviour and data races.

- `channel(capacity)` returns the two halves of a queue holding at most
  `capacity` items, and panics with a message containing `capacity` if it is
  0. Storage is allocated once; `push` and `pop` never allocate.
- `push(value)` adds an item, or returns `Err(value)` when the queue is full.
  `pop` removes the oldest item (`None` when empty); `peek` borrows it
  without removing it. Items come out in the order they went in, and the
  queue wraps around its storage indefinitely.
- `len`/`is_empty` count waiting items (either half may ask); `capacity` is
  the maximum. `is_abandoned` tells each half whether the other has been
  dropped. Items still queued when the producer is dropped stay available to
  the consumer; whatever is left when both halves are gone is dropped,
  exactly once each.
- `Producer<T>` and `Consumer<T>` must be `Send` when `T: Send`, and must
  work with any `T`, including zero-sized types and types that aren't
  `Send` (used from one thread).
- The `Iterator` impl on `Consumer` pops until the queue is empty.
