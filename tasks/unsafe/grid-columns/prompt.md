# Mutable column views of a grid

`Grid<T>` in `src/lib.rs` stores its cells row by row in one `Vec<T>`.
Rows are easy to borrow mutably, but a column's cells are spread through the
vector. Implement mutable column views using raw pointers and `unsafe`; give
each `unsafe` block (and `unsafe impl`) a `// SAFETY:` comment. Standard
library only, no extra crates. Keep every public name and signature; you may
add private fields. The tests run under Miri, so the code must have no
undefined behaviour under its aliasing rules.

- `Grid::columns_mut()` returns one `ColumnMut` per column, left to right,
  all usable at the same time while the grid stays mutably borrowed. A grid
  with no columns gives an empty `Vec`; with no rows, every view is empty.
- `Grid::column_mut(col)` returns the view of one column and panics with a
  message containing `out of range` if `col >= cols()`.
- In a `ColumnMut`, cell `i` is the cell in row `i` of that column.
  `len()` is the number of rows. `get(i)` and `get_mut(i)` return `None`
  when `i >= len()`. `swap(i, j)` swaps two cells and panics if either index
  is out of range; `i == j` is allowed.
- `iter_mut()` yields `&mut T` to each cell of the column, top to bottom,
  with an exact length. `into_iter_mut(self)` does the same but its
  references live as long as the grid borrow, not the view.
- `ColumnMut` and `ColumnIterMut` are `Send` when `T: Send` and `Sync` when
  `T: Sync`, so different columns can be filled on different threads.
- No cell is ever cloned, moved out, or dropped by the views.
