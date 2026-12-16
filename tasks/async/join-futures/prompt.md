# Joining futures without an async runtime

Implement three things in `src/lib.rs` using only the standard library (no
external crates):

1. `join(a, b)`: a future that runs two futures concurrently and resolves to
   `(a_output, b_output)`.
2. `join_all(futures)`: a future that runs a `Vec` of futures concurrently and
   resolves to their outputs **in the original order**.
3. `block_on(future)`: runs a future to completion on the current thread. It
   must sleep while the future is pending and wake up when the future's
   `Waker` is called, including from another thread. Don't busy-loop.

Requirements for `join` and `join_all`:

- Each poll polls every child future that hasn't finished yet.
- A child that has finished is **never polled again**.
- They must work with any future, including `!Unpin` ones such as `async`
  blocks that borrow local variables. Boxing children is fine.
- They resolve as soon as every child has finished. `join_all` of an empty
  `Vec` resolves immediately to an empty `Vec`.

Keep the public names and signatures (you may change the struct fields). No
`unsafe`.
