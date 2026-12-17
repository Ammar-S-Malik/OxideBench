# A fair async semaphore

Implement `Semaphore` in `src/lib.rs`: an async semaphore for a
single-threaded executor that hands out permits strictly in the order tasks
started waiting. Standard library only, no `unsafe`, no extra crates. Keep
every public name and signature.

- `Semaphore::new(permits)`; `available()` is the number of free permits.
- `acquire()` returns an `Acquire` future (which is `Unpin`) that resolves to
  a `Permit`. Dropping a `Permit` gives its permit back.
- **Fairness.** Waiters are served first come, first served, by the order in
  which their `Acquire` was first polled and had to wait. A permit is never
  taken by a newer request while an older one is waiting: `try_acquire()`
  returns `None` whenever anyone is waiting, and an `Acquire` polled for the
  first time while others wait joins the back of the queue even if a permit
  is free.
- **Waking.** When a permit becomes free, the waker of the waiter at the
  front of the queue is woken (the waker from its most recent poll). Only
  waiters that can now get a permit are woken. When a woken waiter takes its
  permit and more permits are still free, the next waiter is woken too.
- **Cancellation.** Dropping an `Acquire` that is waiting removes it from the
  queue. If that lets the new front waiter get a permit, that waiter is
  woken. No permit is ever lost.
