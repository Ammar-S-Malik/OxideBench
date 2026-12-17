# A one-shot channel

Implement `channel()` in `src/lib.rs`: a channel that carries a single value
from a `Sender` to a `Receiver` that is awaited as a future. It must work
across threads and with any executor. Standard library only, no `unsafe`, no
extra crates. Keep every public name and signature.

- `Sender::send(self, value)` delivers the value and wakes the receiver's
  task. If the receiver was already dropped it returns `Err(value)`.
- `Sender::is_closed()` is `true` once the receiver has been dropped.
- Dropping a `Sender` without sending wakes the receiver, which then resolves
  to `Err(Canceled)`.
- `Receiver` implements `Future<Output = Result<T, Canceled>>` and is
  `Unpin`. When it is polled while nothing has happened yet, it stores the
  context's waker and returns `Pending`; if it is polled again with a
  different waker, only the newest waker is woken. A value sent before the
  first poll is returned by that poll.
- `Receiver::try_recv()` returns `Ok(Some(value))` if a value has arrived,
  `Ok(None)` if not yet, and `Err(Canceled)` if the sender was dropped without
  sending. After it has returned the value, polling the receiver again is not
  required to work.
- `Sender<T>` and `Receiver<T>` are `Send` when `T: Send`.
