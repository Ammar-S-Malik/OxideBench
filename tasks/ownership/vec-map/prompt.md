# A small map that hands out mutable borrows

Finish `VecMap` in `src/lib.rs`: a map kept as a `Vec` of `(key, value)`
pairs in insertion order, for small sizes where a linear scan is fine.
Several methods return `&mut V` from inside `&mut self`; write them so they
compile on today's borrow checker. Standard library only, no `unsafe`, no
extra crates. Keep every public name and signature. Keys are compared with
`==`; never clone a key.

- `insert(key, value)` replaces the value of an existing key (keeping its
  position) and returns the old value, or appends.
- `get(&key)` and `get_mut(&key)`.
- `get_or_insert_with(key, f)` returns the existing value for `key`, or
  appends `(key, f())` and returns the new value. `f` is called only when
  the key is missing.
- `find_or_insert(pred, key, value)` returns the value of the **first**
  entry whose key satisfies `pred`; if none does, appends `(key, value)` and
  returns it.
- `get_two_mut(&a, &b)` returns both values mutably, or `None` if either key
  is missing or `a == b`.
- `longest_mut()` returns the value with the most characters (`V: AsRef<str>`;
  the first such on ties), or `None` when empty.
- `remove_where(pred)` removes every entry for which `pred(&key, &mut value)`
  returns `true` (it may change values it keeps), keeps the rest in order,
  and returns the removed pairs in order.
- `iter_mut()` yields `(&K, &mut V)` in order.
