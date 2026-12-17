# An async `Notify`

Implement `Notify` in `src/lib.rs`: a way for async tasks to wait until
another task tells them to continue. Standard library only (no tokio, no
futures crate), no `unsafe`. Keep every public name and signature; add any
private fields, types and trait impls you need (including `Drop`). `Notify`
must be `Send + Sync`, and `Notified` must be `Send`.

Behaviour:

- `notified()` returns a future and registers it as a waiter **immediately**,
  in creation order, even before it is first polled. It completes (returns
  `Ready(())`) once it has been notified. Polling it again after that keeps
  returning `Ready`.
- `notify_one()` notifies the oldest registered waiter that hasn't been
  notified yet, waking its task if it has been polled. If there is no such
  waiter, it stores a permit instead; at most one permit is stored, however
  many times it is called. A waiter that is polled while a permit is stored
  consumes it and completes at once.
- `notify_waiters()` notifies every waiter registered at that moment (polled
  or not) and wakes their tasks. It stores no permit.
- If a waiter that was picked by `notify_one()` is dropped before it
  completes, that notification passes on as if `notify_one()` were called
  again (to the next waiter, or as the permit). A notification from
  `notify_waiters()` is not passed on. A dropped waiter leaves the queue.
- `waiting()` is the number of registered waiters not yet notified.
- Wake a task only when its waiter is notified, and never hold a lock while
  calling a waker.
