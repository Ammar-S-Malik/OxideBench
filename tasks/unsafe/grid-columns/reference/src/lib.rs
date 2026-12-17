use std::marker::PhantomData;
use std::ptr::NonNull;

/// A row-major grid of `rows * cols` cells.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Grid<T> {
    cells: Vec<T>,
    rows: usize,
    cols: usize,
}

impl<T> Grid<T> {
    /// # Panics
    /// If `cells.len() != rows * cols`.
    #[must_use]
    pub fn from_vec(rows: usize, cols: usize, cells: Vec<T>) -> Self {
        assert_eq!(cells.len(), rows * cols, "cell count must be rows * cols");
        Self { cells, rows, cols }
    }

    #[must_use]
    pub fn rows(&self) -> usize {
        self.rows
    }

    #[must_use]
    pub fn cols(&self) -> usize {
        self.cols
    }

    #[must_use]
    pub fn get(&self, row: usize, col: usize) -> Option<&T> {
        if row < self.rows && col < self.cols {
            self.cells.get(row * self.cols + col)
        } else {
            None
        }
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.cells
    }

    pub fn rows_mut(&mut self) -> impl Iterator<Item = &mut [T]> {
        let cols = self.cols.max(1);
        self.cells.chunks_mut(cols).take(self.rows)
    }

    /// One mutable view per column, all usable at the same time.
    pub fn columns_mut(&mut self) -> Vec<ColumnMut<'_, T>> {
        let base = NonNull::from(self.cells.as_mut_slice()).cast::<T>();
        (0..self.cols)
            .map(|c| ColumnMut {
                // SAFETY: `c < cols`, so the offset is inside the allocation
                // (or `rows == 0` and no cell is ever read through it).
                start: unsafe { base.add(c.min(self.cells.len())) },
                len: self.rows,
                stride: self.cols,
                _grid: PhantomData,
            })
            .collect()
    }

    /// A mutable view of one column.
    ///
    /// # Panics
    /// If `col >= cols`.
    pub fn column_mut(&mut self, col: usize) -> ColumnMut<'_, T> {
        assert!(col < self.cols, "column {col} out of range");
        self.columns_mut().swap_remove(col)
    }
}

/// A mutable view of one column of a [`Grid`]. Cells are numbered from the
/// top row down.
pub struct ColumnMut<'a, T> {
    start: NonNull<T>,
    len: usize,
    stride: usize,
    _grid: PhantomData<&'a mut T>,
}

// SAFETY: a `ColumnMut` is a set of `&mut T` to cells no other view can reach.
unsafe impl<T: Send> Send for ColumnMut<'_, T> {}
// SAFETY: `&ColumnMut` only gives out `&T`.
unsafe impl<T: Sync> Sync for ColumnMut<'_, T> {}

impl<'a, T> ColumnMut<'a, T> {
    fn cell(&self, i: usize) -> NonNull<T> {
        debug_assert!(i < self.len);
        // SAFETY: `i < len`, so the cell lies inside the grid.
        unsafe { self.start.add(i * self.stride) }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn get(&self, i: usize) -> Option<&T> {
        // SAFETY: the cell belongs to this view only; `&self` keeps it shared.
        (i < self.len).then(|| unsafe { self.cell(i).as_ref() })
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        // SAFETY: the cell belongs to this view only; `&mut self` keeps it unique.
        (i < self.len).then(|| unsafe { self.cell(i).as_mut() })
    }

    /// # Panics
    /// If `i` or `j` is out of range.
    pub fn swap(&mut self, i: usize, j: usize) {
        assert!(i < self.len && j < self.len, "index out of range");
        // SAFETY: both cells belong to this view; `ptr::swap` allows i == j.
        unsafe { std::ptr::swap(self.cell(i).as_ptr(), self.cell(j).as_ptr()) };
    }

    pub fn iter_mut(&mut self) -> ColumnIterMut<'_, T> {
        ColumnIterMut {
            start: self.start,
            next: 0,
            len: self.len,
            stride: self.stride,
            _col: PhantomData,
        }
    }

    /// Turns the view into an iterator that keeps the grid's lifetime.
    #[must_use]
    pub fn into_iter_mut(self) -> ColumnIterMut<'a, T> {
        ColumnIterMut {
            start: self.start,
            next: 0,
            len: self.len,
            stride: self.stride,
            _col: PhantomData,
        }
    }
}

/// Iterator over a column's cells, top to bottom.
pub struct ColumnIterMut<'a, T> {
    start: NonNull<T>,
    next: usize,
    len: usize,
    stride: usize,
    _col: PhantomData<&'a mut T>,
}

// SAFETY: as for `ColumnMut`.
unsafe impl<T: Send> Send for ColumnIterMut<'_, T> {}
// SAFETY: as for `ColumnMut`.
unsafe impl<T: Sync> Sync for ColumnIterMut<'_, T> {}

impl<'a, T> Iterator for ColumnIterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<&'a mut T> {
        if self.next == self.len {
            return None;
        }
        // SAFETY: each cell of the column is yielded once, so the `&mut`s
        // never overlap, and the column view or grid stays borrowed for 'a.
        let item = unsafe { self.start.add(self.next * self.stride).as_mut() };
        self.next += 1;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        let n = self.len - self.next;
        (n, Some(n))
    }
}

impl<T> ExactSizeIterator for ColumnIterMut<'_, T> {}
