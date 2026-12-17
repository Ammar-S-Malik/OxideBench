# Async helpers without a runtime

Finish `src/lib.rs`. Standard library only, no `unsafe`, no extra crates.

- `now_or_never(fut)` polls `fut` exactly once, with a waker that does
  nothing, and returns `Some(output)` if it was ready or `None` if it was
  pending. Keep its signature.
- Add `pub async fn retry(attempts, op)`. `op` is an **async closure** called
  with the attempt number (`0`, `1`, ...) that returns `Result<T, E>`. `retry`
  awaits each call in turn and returns `Ok` with the first success. If all
  `attempts` calls fail it returns `Err` with every error, in order
  (`attempts == 0` gives `Err` of an empty `Vec`).
- Add `pub async fn map_all(items, f)`. `f` is an **async closure** taking one
  item by value. `map_all` awaits `f` on each item in order, one at a time,
  and returns the outputs as a `Vec`.

Callers pass async closures (`async |x| { ... }`) that mutate the variables
they capture and keep them borrowed across `.await` points, for example:

```rust
let mut seen = Vec::new();
let r = now_or_never(retry(5, async |i| {
    seen.push(i);
    if i < 2 { Err("not yet") } else { Ok(i) }
}));
assert_eq!(r, Some(Ok(2)));
```
