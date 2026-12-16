use std::io::BufRead;

/// An iterator whose items may borrow from the iterator itself.
pub trait LendingIterator {
    type Item<'a>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>>;

    /// Number of remaining items.
    fn count(mut self) -> usize
    where
        Self: Sized,
    {
        let mut n = 0;
        while self.next().is_some() {
            n += 1;
        }
        n
    }
}

/// Overlapping mutable windows over a slice.
pub struct WindowsMut<'s, T> {
    slice: &'s mut [T],
    size: usize,
    pos: usize,
}

/// # Panics
/// If `size` is zero.
pub fn windows_mut<T>(slice: &mut [T], size: usize) -> WindowsMut<'_, T> {
    assert!(size > 0, "window size must be non-zero");
    WindowsMut {
        slice,
        size,
        pos: 0,
    }
}

impl<T> LendingIterator for WindowsMut<'_, T> {
    type Item<'a>
        = &'a mut [T]
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        let range = self.pos..self.pos + self.size;
        let window = self.slice.get_mut(range)?;
        self.pos += 1;
        Some(window)
    }
}

/// Lends one line at a time from a reader, reusing a single buffer.
pub struct LineReader<R> {
    reader: R,
    buf: String,
}

impl<R: BufRead> LineReader<R> {
    pub fn new(reader: R) -> Self {
        Self {
            reader,
            buf: String::new(),
        }
    }
}

impl<R: BufRead> LendingIterator for LineReader<R> {
    type Item<'a>
        = std::io::Result<&'a str>
    where
        Self: 'a;

    fn next(&mut self) -> Option<Self::Item<'_>> {
        self.buf.clear();
        match self.reader.read_line(&mut self.buf) {
            Ok(0) => None,
            Ok(_) => {
                let line = self.buf.strip_suffix('\n').unwrap_or(&self.buf);
                Some(Ok(line.strip_suffix('\r').unwrap_or(line)))
            }
            Err(e) => Some(Err(e)),
        }
    }
}
