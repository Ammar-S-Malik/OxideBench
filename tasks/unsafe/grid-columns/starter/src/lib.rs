use std::marker::PhantomData;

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
        todo!()
    }

    /// A mutable view of one column.
    ///
    /// # Panics
    /// If `col >= cols`.
    pub fn column_mut(&mut self, col: usize) -> ColumnMut<'_, T> {
        let _ = col;
        todo!()
    }
}

/// A mutable view of one column of a [`Grid`]. Cells are numbered from the
/// top row down.
pub struct ColumnMut<'a, T> {
    _todo: PhantomData<&'a mut T>,
}

impl<'a, T> ColumnMut<'a, T> {
    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub fn get(&self, i: usize) -> Option<&T> {
        let _ = i;
        todo!()
    }

    pub fn get_mut(&mut self, i: usize) -> Option<&mut T> {
        let _ = i;
        todo!()
    }

    /// # Panics
    /// If `i` or `j` is out of range.
    pub fn swap(&mut self, i: usize, j: usize) {
        let _ = (i, j);
        todo!()
    }

    pub fn iter_mut(&mut self) -> ColumnIterMut<'_, T> {
        todo!()
    }

    /// Turns the view into an iterator that keeps the grid's lifetime.
    #[must_use]
    pub fn into_iter_mut(self) -> ColumnIterMut<'a, T> {
        todo!()
    }
}

/// Iterator over a column's cells, top to bottom.
pub struct ColumnIterMut<'a, T> {
    _todo: PhantomData<&'a mut T>,
}

impl<'a, T> Iterator for ColumnIterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<&'a mut T> {
        todo!()
    }
}

impl<T> ExactSizeIterator for ColumnIterMut<'_, T> {}
