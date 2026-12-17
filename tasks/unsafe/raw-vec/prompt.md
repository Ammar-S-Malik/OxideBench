# A growable array on `std::alloc`

Implement `MyVec<T>` in `src/lib.rs`, a growable array like `Vec<T>`, by
allocating memory yourself with `std::alloc`. Don't use `Vec`, `Box`,
`VecDeque`, `String` or any other standard collection to store the values.

| Item | Behaviour |
|---|---|
| `new()` | Empty, allocates nothing. Must be a `const fn`. |
| `with_capacity(n)` | Empty, with room for at least `n` values. |
| `push(v)`, `pop()` | Add at the end; remove and return the last value. |
| `insert(i, v)` | Inserts at index `i`, shifting later values right. Panics if `i > len`. |
| `remove(i)` | Removes and returns the value at `i`, shifting later values left. Panics if `i >= len`. |
| `truncate(n)` | Drops every value from index `n` on; does nothing if `n >= len`. |
| `clear()` | Drops every value. |
| `len()`, `is_empty()`, `capacity()` | As for `Vec`. |

- `capacity()` is `0` for a new non-zero-sized `T`, and `usize::MAX` when `T`
  is zero-sized (zero-sized values never allocate).
- `MyVec<T>` dereferences to `[T]` (`Deref` and `DerefMut`), so slice methods
  and indexing work.
- Implement `Default`, `Debug` (like a list), `Clone` when `T: Clone`,
  `FromIterator<T>` and `Extend<T>`.
- `MyVec<T>` is `Send` when `T: Send` and `Sync` when `T: Sync`.
- `for x in &v` and `for x in &mut v` iterate like slices.
- `IntoIterator` for `MyVec<T>` gives `IntoIter<T>`, which yields values by
  value from the front, also implements `DoubleEndedIterator` and
  `ExactSizeIterator`, and drops whatever it didn't yield when it is dropped.

Every value must be dropped exactly once and all memory freed: no leaks, no
double drops. This task is checked with Miri for undefined behaviour and
leaks. Comment each `unsafe` block with why it is sound.
