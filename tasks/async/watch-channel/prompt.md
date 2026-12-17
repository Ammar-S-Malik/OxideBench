# A watch channel

Implement `channel(initial)` in `src/lib.rs`: a channel that holds one
current value. A `Sender` replaces it, and any number of `Receiver`s are
told that it changed. Receivers only ever see the latest value; values sent
in between are skipped. It must work across threads and with any executor.
Standard library only, no `unsafe`, no extra crates. Keep every public name
and signature.

Each receiver remembers which value it has *seen*. A new channel's first
receiver has seen the initial value.

- `Sender::send(&self, value)` stores the value and wakes every receiver that
  is waiting in `changed()`. It succeeds even when no receiver is left.
- `Sender::send_if_modified(&self, f)` calls `f` on the stored value in
  place. If `f` returns `true`, receivers are told it changed, exactly as
  for `send`; if `false`, nobody is told, but the edit stays. Returns what
  `f` returned.
- `Sender::receiver_count()` is the number of live receivers.
- `Sender::subscribe()` makes a new receiver that has seen the current value.
- `Receiver::clone()` makes a new receiver that has seen exactly what the
  original has seen.
- `Receiver::get()` returns a clone of the current value without marking it
  seen. `get_and_mark()` returns it and marks it seen.
- `Receiver::has_changed()` is `Ok(true)` if there is a value this receiver
  hasn't seen, `Err(Closed)` if there isn't and the sender has been dropped,
  and `Ok(false)` otherwise.
- `Receiver::changed()` returns a future. It resolves to `Ok(())` as soon as
  there is a value this receiver hasn't seen, and marks it seen. If there
  isn't one and the sender has been dropped, it resolves to `Err(Closed)`.
  Otherwise it returns `Pending` and stores the context's waker; if the same
  receiver's future is polled again with another waker, only the newest one
  is woken.
- Dropping the sender wakes every waiting receiver.
- `Sender<T>` and `Receiver<T>` are `Send` and `Sync` when `T` is `Send`.
