# An aligned byte buffer

`src/lib.rs` declares `AlignedBuf`, a growable byte buffer (like `Vec<u8>`)
whose storage always starts at an address that is a multiple of a chosen
alignment. Implement every `todo!()` so each item does what its doc comment
says. Keep every public name, signature and trait impl; you may change
private fields and helpers. Standard library only. You will need `unsafe`
(`std::alloc`); give every `unsafe` block a `// SAFETY:` comment. The tests
also run under Miri, so there must be no undefined behaviour and no leaks.

Details:

- `align` must be a power of two no larger than 4096; anything else is
  `BadAlign(align)`.
- `as_ptr()` is always a multiple of `align()`, even for an empty buffer
  that has allocated nothing (an empty buffer with capacity 0 owns no
  allocation).
- Growth (`reserve`, and through it `push`, `extend_from_slice`,
  `resize`): when more room is needed, the new capacity is the largest of
  what is needed, twice the old capacity, and 8. Existing bytes are kept.
- `shrink_to_fit` makes the capacity equal to the length; at length 0 it
  frees the allocation.
- The buffer derefs to `[u8]` (its first `len` bytes). Clones keep the
  alignment; equality compares contents only. `Debug` prints
  `AlignedBuf { align: A, bytes: [..] }`.
- `AlignedBuf` is `Send` and `Sync`.
