# A generational slot map

Implement `SlotMap<T>` in `src/lib.rs`. Values live in a `Vec` of slots; a
`Key` is a slot index plus a generation. Removing an entry frees its slot
for reuse and makes every key to it stale forever, so an old key can never
reach a value inserted later into the same slot. You will need `unsafe`
(store values as `MaybeUninit<T>` so free slots hold no value); standard
library only, no extra crates. Keep every public name and signature; you may
change the private fields of `Key` and `SlotMap`.

- `insert`, `get`, `get_mut`, `contains` and `remove` take O(1) time.
  `insert` reuses the most recently freed slot first, otherwise it adds a
  slot at the end. `capacity` is the number of slots, used or free.
- `get2_mut(a, b)` returns mutable references to two different live
  entries, or `None` if either key is stale or they are the same entry.
- `iter`, `iter_mut` and `retain` visit live entries in slot order.
  `retain` removes (and drops) entries for which the closure returns false;
  if the closure panics, the map must stay valid with nothing dropped twice.
- `clear` removes everything. `Clone` copies every value and the free list,
  so both maps hand out the same keys afterwards.
- Every value is dropped exactly once: when removed, when the map is
  cleared, or when the map is dropped. The tests also run under Miri.
