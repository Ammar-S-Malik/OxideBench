//! A typed arena: allocate through `&self`, free everything at once.

use std::cell::RefCell;

const FIRST_CHUNK: usize = 8;

/// Allocates values that live as long as the arena.
///
/// Values are stored in chunks. A chunk is a `Vec` that is only ever pushed
/// to while below its capacity, so it never reallocates and its values never
/// move. When a chunk is full a new, larger one is started.
pub struct Arena<T> {
    chunks: RefCell<Vec<Vec<T>>>,
}

impl<T> Arena<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            chunks: RefCell::new(Vec::new()),
        }
    }

    pub fn alloc(&self, value: T) -> &T {
        let mut chunks = self.chunks.borrow_mut();
        if chunks.last().is_none_or(|c| c.len() == c.capacity()) {
            let cap = chunks.last().map_or(FIRST_CHUNK, |c| c.capacity() * 2);
            chunks.push(Vec::with_capacity(cap));
        }
        let chunk = chunks
            .last_mut()
            .expect("a chunk with room was just ensured");
        chunk.push(value);
        // `as_mut_ptr` does not create a reference to the chunk's existing
        // values, so references handed out earlier stay valid.
        let slot = chunk.as_ptr().wrapping_add(chunk.len() - 1);
        // SAFETY: `slot` points to the value just pushed. The chunk never
        // reallocates (we only push below capacity), and chunks are never
        // removed or shrunk while `&self` is borrowed (only `&mut self` and
        // `self` methods touch existing values), so the value stays put and
        // unchanged for the reference's lifetime.
        unsafe { &*slot }
    }

    #[must_use]
    pub fn len(&self) -> usize {
        self.chunks.borrow().iter().map(Vec::len).sum()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.chunks.get_mut().iter_mut().flatten()
    }

    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.chunks.into_inner().into_iter().flatten().collect()
    }
}

impl<T> Default for Arena<T> {
    fn default() -> Self {
        Self::new()
    }
}
