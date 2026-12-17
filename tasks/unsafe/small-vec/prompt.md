# A vector with inline storage

Implement `SmallVec<T, const N: usize>` in `src/lib.rs`: a growable array that
keeps up to `N` values inline, inside the struct, and moves them to a heap
`Vec<T>` the first time it needs room for more. Standard library only. Don't
require `T: Default`, `T: Clone` or `T: Copy` except where stated.

| Item | Behaviour |
|---|---|
| `new()` | Empty and inline. Must be a `const fn`. |
| `push(v)` | Adds at the end. Pushing the `N + 1`th value moves everything to the heap. |
| `pop()` | Removes and returns the last value. |
| `len()`, `is_empty()` | As usual. |
| `spilled()` | `true` once the values have moved to the heap. It stays `true` even if values are popped. |
| `capacity()` | `N` while inline; the heap `Vec`'s capacity once spilled. |
| `clear()` | Drops every value; keeps the inline or heap storage it had. |

- `SmallVec` dereferences to `[T]` (`Deref` and `DerefMut`).
- Implement `Default`, `Debug` (like a list), `Clone` when `T: Clone` (the
  clone is inline if it fits in `N`), `FromIterator<T>` and `Extend<T>`.
- With `N == 0` the first push spills.
- Every value must be dropped exactly once: no leaks, no double drops, and no
  reads of values that were never written.

This task is checked with Miri for undefined behaviour and leaks. Comment each
`unsafe` block with why it is sound.
