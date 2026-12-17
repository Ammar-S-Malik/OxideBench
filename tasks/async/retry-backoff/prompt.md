# Retries with exponential backoff

Finish `src/lib.rs` using tokio's timer (`tokio::time`). Don't add other
crates and don't use `unsafe`. Keep every public name and signature.

`Backoff` describes a retry policy: at most `max_attempts` attempts; after
the `k`th failed attempt (counting from 1) wait `initial × factor^(k-1)`,
but never more than `max_delay`. Nothing is waited after the last attempt.

- `Backoff::delays()` returns those waits in order: one fewer than
  `max_attempts` (none if `max_attempts` is 0 or 1). Multiplication must not
  overflow or panic, however large the numbers; anything past `max_delay` is
  `max_delay`.
- `retry(&policy, op)` calls `op(attempt)` with attempt numbers starting at 1,
  awaiting each returned future, and sleeping between failures as above. It
  returns the first `Ok`. If every attempt fails it returns
  `RetryError { attempts, last }` with the number of attempts made and the
  last error. With `max_attempts == 0` it calls nothing and returns
  `Err(RetryError { attempts: 0, last: None })`.
- `retry_with_timeout(&policy, per_attempt, op)` is the same, except each
  attempt that doesn't finish within `per_attempt` is dropped and counts as
  a failure with `AttemptError::TimedOut`; ordinary errors are
  `AttemptError::Failed(e)`.
