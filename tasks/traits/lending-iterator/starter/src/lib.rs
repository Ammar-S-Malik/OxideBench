use std::io::BufRead;

/// An iterator whose items may borrow from the iterator itself.
pub trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>>;

    /// Number of remaining items.
    fn count(self) -> usize
    where
        Self: Sized;
}

/// Overlapping mutable windows over a slice.
pub struct WindowsMut<'s, T> {
    slice: &'s mut [T],
    size: usize,
}

/// # Panics
/// If `size` is zero.
pub fn windows_mut<T>(slice: &mut [T], size: usize) -> WindowsMut<'_, T> {
    let _ = (slice, size);
    todo!()
}

/// Lends one line at a time from a reader, reusing a single buffer.
pub struct LineReader<R> {
    reader: R,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(reader: R) -> Self {
        Self { reader }
    }
}
