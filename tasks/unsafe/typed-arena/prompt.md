# A typed arena

Implement `Arena<T>` in `src/lib.rs`: an allocator that stores values through a
shared `&self` and hands out references to them, so many values can be
allocated and used at the same time. Standard library only.

| Item | Behaviour |
|---|---|
| `new()` | Empty arena. |
| `alloc(&self, value) -> &T` | Stores `value` and returns a reference to it, valid as long as the arena is borrowed. |
| `len(&self)`, `is_empty(&self)` | How many values have been allocated. |
| `iter_mut(&mut self)` | Every value, in allocation order. |
| `into_vec(self) -> Vec<T>` | Every value, in allocation order. |

- A value never moves once allocated: references and pointers to it stay
  valid while more values are allocated.
- Values may hold references to other values in the same arena, including
  cycles, for example graph nodes linked by `Cell<Option<&'a Node<'a>>>`
  allocated in an `&'a Arena<Node<'a>>`.
- Dropping the arena drops every value exactly once. Don't leak.
- Implement `Default`.

This task is checked with Miri for undefined behaviour and leaks. Comment each
`unsafe` block with why it is sound.
