# First success wins

Implement `first_ok(futures, deadline)` in `src/lib.rs` with Tokio. It
starts every future at once, each as its own Tokio task, and returns the
`Ok` value of whichever succeeds first. Keep the signature and the
`FirstOkError` type; you may use any Tokio features already enabled in
`Cargo.toml`. No `unsafe`, no extra crates.

- An empty list returns `Err(FirstOkError::Empty)` straight away.
- Failures are skipped while the other futures keep running.
- If every future fails, return `Err(FirstOkError::AllFailed(errors))` with
  the errors in the order the futures were given, not the order they
  finished.
- If `deadline` passes before any future succeeds, return
  `Err(FirstOkError::TimedOut(errors))` with the errors that arrived before
  the deadline, in the order they arrived.
- As soon as `first_ok` has an answer (a success or the deadline), every
  future still running is cancelled: it must not keep running in the
  background. The same holds if the caller drops the `first_ok` future
  before it finishes.
- If one of the futures panics, `first_ok` panics with the same payload.

The tests run on Tokio's current-thread runtime with paused time, and check
how long each call takes in virtual time.
