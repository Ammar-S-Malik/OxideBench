use std::mem::MaybeUninit;

/// A FIFO queue holding at most `N` values inline.
pub struct RingBuffer<T, const N: usize> {
    buf: [MaybeUninit<T>; N],
    /// Index of the oldest value.
    head: usize,
    /// Number of stored values. Slots `head, head + 1, ..., head + len - 1`
    /// (mod `N`) are initialised; all others are not.
    len: usize,
}

impl<T, const N: usize> RingBuffer<T, N> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            buf: [const { MaybeUninit::uninit() }; N],
            head: 0,
            len: 0,
        }
    }

    /// Physical index of the `i`th value. Only called when `N > 0`.
    fn slot(&self, i: usize) -> usize {
        (self.head + i) % N
    }

    pub fn push(&mut self, value: T) -> Result<(), T> {
        if self.is_full() {
            return Err(value);
        }
        let idx = self.slot(self.len);
        self.buf[idx].write(value);
        self.len += 1;
        Ok(())
    }

    pub fn push_overwrite(&mut self, value: T) -> Option<T> {
        if N == 0 {
            return Some(value);
        }
        let evicted = if self.is_full() { self.pop() } else { None };
        let idx = self.slot(self.len);
        self.buf[idx].write(value);
        self.len += 1;
        evicted
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }
        // SAFETY: `len > 0`, so the slot at `head` is initialised. Moving
        // `head` past it below marks it uninitialised, so it is read once.
        let value = unsafe { self.buf[self.head].assume_init_read() };
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(value)
    }

    #[must_use]
    pub fn peek(&self) -> Option<&T> {
        if self.len == 0 {
            return None;
        }
        // SAFETY: `len > 0`, so the slot at `head` is initialised.
        Some(unsafe { self.buf[self.head].assume_init_ref() })
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> + '_ {
        (0..self.len).map(move |i| {
            // SAFETY: `i < len`, so this slot is initialised, and `&self`
            // keeps it from being removed while the reference lives.
            unsafe { self.buf[self.slot(i)].assume_init_ref() }
        })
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
    pub fn is_full(&self) -> bool {
        self.len == N
    }

    #[must_use]
    pub const fn capacity(&self) -> usize {
        N
    }

    pub fn clear(&mut self) {
        while self.pop().is_some() {}
    }
}

impl<T, const N: usize> Default for RingBuffer<T, N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T, const N: usize> Drop for RingBuffer<T, N> {
    fn drop(&mut self) {
        self.clear();
    }
}
