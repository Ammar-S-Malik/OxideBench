# A doubly linked list with a cursor

Implement `List<T>` in `src/lib.rs`: a doubly linked list where each value
lives in its own heap node. Don't use `std::collections::LinkedList`, `Vec`,
`VecDeque` or `Rc`/`RefCell` to hold the values.

`List<T>`:

| Item | Behaviour |
|---|---|
| `new()` | Empty list. |
| `push_front(v)`, `push_back(v)` | Add at either end. |
| `pop_front()`, `pop_back()` | Remove and return the value at either end. |
| `front()`, `back()` | `Option<&T>`. |
| `len()`, `is_empty()` | As usual, both O(1). |
| `iter()` | Iterates front to back over `&T`; also `DoubleEndedIterator`, and `ExactSizeIterator`. |
| `iter_mut()` | The same over `&mut T`. |
| `cursor_front_mut()` | A `CursorMut` at the front element. |

Also implement `Default`, `Debug` (like a list), `FromIterator<T>`, `Drop`
(drops every value exactly once) and `IntoIterator` for `&List<T>`. `List<T>`
is `Send` when `T: Send` and `Sync` when `T: Sync`.

`CursorMut<'_, T>` points either at an element or at the **ghost** position,
which sits between the back and the front. `cursor_front_mut()` on an empty
list starts at the ghost.

| Method | Behaviour |
|---|---|
| `current()` | `Option<&mut T>`; `None` at the ghost. |
| `index()` | Position of the current element counted from the front; `None` at the ghost. |
| `move_next()` | To the next element; from the back to the ghost; from the ghost to the front. |
| `move_prev()` | To the previous element; from the front to the ghost; from the ghost to the back. |
| `insert_after(v)` | Inserts right after the current element, or at the front if at the ghost. The cursor doesn't move. |
| `insert_before(v)` | Inserts right before the current element, or at the back if at the ghost. The cursor doesn't move (its `index()` goes up by one). |
| `remove_current()` | Removes and returns the current element and moves to the element after it (the ghost if it was the back). `None` at the ghost. |

All operations except iteration are O(1). This task is checked with Miri for
undefined behaviour and leaks. Comment each `unsafe` block with why it is
sound.
