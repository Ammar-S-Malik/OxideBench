# A bump allocator

Implement `Bump` in `src/lib.rs`: an allocator that hands out unique
references (`BumpRef<'_, T>`, which works like `&mut T`) into large chunks
of memory it owns, from a shared `&self`, and frees them all at once when it
is reset or dropped. Implement `BumpRef` too: `Deref`, `DerefMut`,
`into_mut`, and `Send`/`Sync` exactly when `&mut T` would be. You will need `unsafe`;
standard library only, no extra crates. Keep every public name and
signature; replace the placeholder field.

- `with_capacity(n)` allocates a first chunk of `n` bytes (at least 1).
  When an allocation doesn't fit, allocate a new, larger chunk (at least
  double the previous one, and big enough for the request); never move or
  free a chunk while references into it can exist.
- Every value must be correctly aligned for its type, including types with
  alignment larger than 8. Zero-sized values take no space.
- Values are never dropped, so `alloc` and `alloc_slice_fill_iter` panic,
  with a message containing `drop`, for any type that needs dropping
  (`std::mem::needs_drop`).
- `alloc_slice_fill_iter` trusts nothing: if the iterator yields fewer
  items than its `len()`, panic with a message containing `fewer`; if it
  yields more, panic.
- `allocated_bytes` counts the bytes of every value handed out (not
  padding) since creation or the last `reset`. `chunk_count` is how many
  chunks are owned. `reset` frees every chunk except the largest, which is
  kept and reused from its start.
- No leaks, and no undefined behaviour: the tests also run under Miri.
