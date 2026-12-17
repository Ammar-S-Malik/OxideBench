# Fixed-size arrays and integer helpers

Implement the functions in `src/lib.rs`. Each one is short when written with
the current standard library; the tests check exact results at the edges
(the largest `u64` values, empty inputs, arrays of non-`Clone` values) and
that results borrow from their input instead of copying it where the doc
comment says so. Keep every signature. Standard library only, no `unsafe`,
no extra crates.

- `parse_header` splits a 10-byte header (`magic`: 4 bytes, `version`: `u16`
  little-endian, `len`: `u32` little-endian) off the front of the input and
  returns it with the remaining bytes (a sub-slice of the input), or `None`
  if there are fewer than 10 bytes. `trailer` reads the last 4 bytes as a
  big-endian `u32`, or `None`.
- `bucketize::<N>` makes `N` empty `Vec`s and pushes each value into bucket
  `value % N`, in order. It panics, with a message containing `bucket`, if
  `N` is 0.
- `transpose` swaps the rows and columns of an `R`×`C` array.
- `flatten_rows` and `flatten_rows_mut` view an array of 3-byte rows as one
  byte slice over the same memory.
- `isqrts` returns the exact integer square root (rounded down) of every
  value, correct for all `u64` values.
- `midpoint(a, b)` is `(a + b) / 2` rounded down, for any `u64` values,
  without overflowing.
- `digits(n)` is the number of decimal digits of `n` (1 for 0).
- `seconds` returns the string halves of an array of pairs, borrowed.
