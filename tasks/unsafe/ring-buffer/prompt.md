# A fixed-capacity ring buffer on `MaybeUninit`

Implement `RingBuffer<T, const N: usize>` in `src/lib.rs`: a FIFO queue that
stores up to `N` values inline in a `[MaybeUninit<T>; N]` array. Don't use
`Vec`, `VecDeque`, `Box` or any other heap allocation, and don't require
`T: Default`, `T: Clone` or `T: Copy`.

| Method | Behaviour |
|---|---|
| `new()` | Empty buffer. Must be a `const fn`. |
| `push(v)` | Adds `v` at the back; `Err(v)` if full. |
| `push_overwrite(v)` | Adds `v`; if full, first removes and returns the oldest value. With `N == 0` it returns `Some(v)`. |
| `pop()` | Removes and returns the oldest value. |
| `peek()` | The oldest value, without removing it. |
| `iter()` | Iterates oldest to newest. |
| `len()`, `is_empty()`, `is_full()`, `capacity()` | As usual; `capacity()` is `N`. |
| `clear()` | Drops every stored value. |

Also implement `Default` (same as `new`) and `Drop` (drops every value still
stored). Every value must be dropped exactly once: no leaks, no double drops.
`N == 0` must work (a buffer that is always full and always empty).

This task is checked with Miri for undefined behaviour. Comment each `unsafe`
block with why it is sound.
