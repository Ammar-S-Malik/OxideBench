# A small `Rc` and `Weak`

Implement the single-threaded reference-counted pointer `Rc<T>` and its
`Weak<T>` handle in `src/lib.rs`, without using `std::rc` or `std::sync`.
Use raw pointers and `unsafe`; give each `unsafe` block a `// SAFETY:`
comment. Standard library only, no extra crates. Keep every public name and
signature. The tests run under Miri, so the code must have no undefined
behaviour, double drops or leaks.

All the `Rc` and `Weak` handles made from one `Rc::new` share one heap
allocation holding the value and two counts.

- `Rc::new(value)` allocates. `Clone` makes another strong handle to the
  same allocation, and `Deref` gives `&T`.
- `Rc::strong_count` and `Rc::weak_count` return the number of live `Rc`
  and `Weak` handles to the allocation. `Rc::ptr_eq` is `true` when both
  point to the same allocation.
- The value is dropped exactly once, when the last `Rc` goes away, even if
  `Weak` handles remain. The allocation is freed when no handle of either
  kind is left.
- `Rc::downgrade` makes a `Weak`. `Weak::upgrade` returns a new `Rc` if the
  value is still alive, else `None`. `Weak::strong_count` is the number of
  live `Rc`s (0 once the value is gone). `Weak::clone` makes another weak
  handle.
- `Weak::new()` (and `Default`) makes a handle that points to nothing,
  allocates nothing, and never upgrades.
- `Rc::get_mut` returns `&mut T` only if this is the only `Rc` and there are
  no `Weak`s; otherwise `None`.
- `Rc::try_unwrap` returns the value if this is the only `Rc` (`Weak`s may
  exist; afterwards they no longer upgrade), and gives the `Rc` back in
  `Err` otherwise. The value is moved out, not dropped.
- `Rc::make_mut` returns `&mut T`, editing in place when `get_mut` would
  succeed. Otherwise it first clones the value into a new allocation that
  this handle now points to; the other handles keep the old one.
- `Rc` and `Weak` must not be `Send` or `Sync`.
