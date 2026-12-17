# Disjoint borrows, chunk views and lazy removal

Implement every function in `src/lib.rs` as its doc comment describes. Keep
every signature. No `unsafe`, no extra crates, and no copying the input into
new buffers where the function returns a view of it.

Rust 1.86 to 1.88 added standard-library methods for exactly these jobs:
borrowing several elements of a slice or several values of a `HashMap`
mutably at once, viewing a slice as fixed-size arrays, and removing matching
elements lazily from a `Vec` or a `HashMap`. Use them; the toolchain is
Rust 1.100.

Details the tests check:
- `transfer` and `rotate_three` return the standard library's
  `std::slice::GetDisjointMutError`: `OverlappingIndices` when an index
  repeats and `IndexOutOfBounds` when one is out of range. On error the slice
  is unchanged.
- `pairs` and `word_checksum` must return slices that point into the input.
- `take_expired` removes a job only when the iterator reaches it: if the
  caller stops early, every job it hasn't reached stays in the vector, in its
  original order.
