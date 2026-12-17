# A broadcast channel

Implement the channel in `src/lib.rs`: a bounded channel where every
receiver gets its own copy of every message. Standard library only (no
tokio, futures or other crates), no `unsafe`. Keep every public name and
signature; replace the placeholder fields with whatever you need.

- `channel(capacity)` returns a sender and one receiver. It panics, with a
  message containing `capacity`, if `capacity` is 0.
- The channel keeps at most the `capacity` most recent messages. `send`
  never waits: when the buffer is full it drops the oldest message. It
  returns how many receivers exist, or `Err(SendError(value))` if there are
  none (a later `subscribe` makes sending work again).
- A receiver sees every message sent after it was created, in order. If it
  fell behind and `n` messages it hadn't seen were dropped, its next receive
  returns `Lagged(n)` and the one after that continues from the oldest
  message still buffered.
- `Sender::subscribe` makes a receiver that sees only later messages.
  Cloning a receiver makes one at the same position. Senders can be cloned;
  the channel closes when the last sender is dropped. A receiver reports
  `Closed` only after it has received everything sent before that.
- `try_recv` never waits. `recv` returns a future that resolves to the next
  message, `Lagged`, or `Closed`. A pending `recv` must be woken by a send
  and by the last sender being dropped, and it must work with any executor
  and from any thread.
- `len` is how many messages this receiver can still receive (at most
  `capacity`); `receiver_count` is how many receivers exist.
- `Sender<T>` is `Send + Sync` and `Receiver<T>` is `Send` when `T: Send`.
