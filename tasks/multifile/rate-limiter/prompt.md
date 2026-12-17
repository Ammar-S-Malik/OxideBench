# Fix the rate limiter

This crate limits requests per key with token buckets. It is split across
`src/clock.rs`, `src/bucket.rs` and `src/limiter.rs`. Users have reported the
bugs below. Find and fix them, wherever they are. Keep every public name and
signature.

**Bug reports**

1. "With 2 tokens per second, waiting 1.5 seconds gives back 2 tokens, not 3."
2. "After a long idle period I can send far more than the burst size."
3. "A request that is refused still uses up tokens."
4. "A brand-new client is refused on its very first request."
5. "`retry_after_ms` sometimes says to retry 1 ms too early."

**How it is supposed to work**

- `TokenBucket::new(capacity, per_second, now_ms)` starts full. Tokens refill
  continuously at `per_second` per second (after 1 ms, `per_second / 1000`
  tokens; fractions are kept, not lost) and never go above `capacity`. Time
  going backwards adds nothing.
- `available` is the number of whole tokens. `try_take(n)` takes `n` tokens
  if there are at least that many, and otherwise takes nothing.
- `wait_ms(n)` is how many milliseconds until `n` tokens are available,
  rounded up so that waiting that long is always enough: 0 if they already
  are, `None` if `n` is more than the capacity or `per_second` is 0.
- `RateLimiter` keeps one bucket per key, created full the first time the key
  is used, and reads the time from its `Clock` on every call.
