//! A bump allocator: hands out references into large chunks of memory and
//! frees them all at once.

use std::alloc::{self, Layout};
use std::cell::{Cell, RefCell};
use std::fmt;
use std::marker::PhantomData;
use std::ops::{Deref, DerefMut};
use std::ptr::NonNull;

const CHUNK_ALIGN: usize = 16;

struct Chunk {
    ptr: NonNull<u8>,
    layout: Layout,
}

pub struct Bump {
    /// Every chunk; the last one is the one being filled.
    chunks: RefCell<Vec<Chunk>>,
    /// Bytes used in the last chunk.
    used: Cell<usize>,
    allocated: Cell<usize>,
}

impl Bump {
    /// A bump allocator whose first chunk holds `capacity` bytes (at least 1).
    #[must_use]
    pub fn with_capacity(capacity: usize) -> Self {
        let bump = Self {
            chunks: RefCell::new(Vec::new()),
            used: Cell::new(0),
            allocated: Cell::new(0),
        };
        bump.add_chunk(capacity.max(1));
        bump
    }

    /// Total bytes handed out since creation or the last `reset`, not
    /// counting alignment padding.
    #[must_use]
    pub fn allocated_bytes(&self) -> usize {
        self.allocated.get()
    }

    /// How many chunks the allocator owns.
    #[must_use]
    pub fn chunk_count(&self) -> usize {
        self.chunks.borrow().len()
    }

    fn add_chunk(&self, size: usize) {
        let layout = Layout::from_size_align(size, CHUNK_ALIGN).expect("chunk size overflow");
        // SAFETY: `size` is at least 1.
        let raw = unsafe { alloc::alloc(layout) };
        let Some(ptr) = NonNull::new(raw) else {
            alloc::handle_alloc_error(layout);
        };
        self.chunks.borrow_mut().push(Chunk { ptr, layout });
        self.used.set(0);
    }

    /// Reserves memory for `layout` and returns a pointer to it.
    fn reserve(&self, layout: Layout) -> NonNull<u8> {
        if layout.size() == 0 {
            // A dangling, well-aligned pointer is valid for zero-sized values.
            return NonNull::without_provenance(
                std::num::NonZeroUsize::new(layout.align()).expect("align is non-zero"),
            );
        }
        loop {
            let chunks = self.chunks.borrow();
            let last = chunks.last().expect("always one chunk");
            let base = last.ptr.as_ptr();
            let start = self.used.get();
            let pad = base.wrapping_add(start).align_offset(layout.align());
            let begin = start.checked_add(pad).expect("overflow");
            let end = begin.checked_add(layout.size()).expect("overflow");
            if end <= last.layout.size() {
                self.used.set(end);
                self.allocated.set(self.allocated.get() + layout.size());
                // SAFETY: `begin < end <= size` keeps the pointer in the chunk.
                return unsafe { NonNull::new_unchecked(base.add(begin)) };
            }
            let next = (last.layout.size() * 2).max(layout.size() + layout.align());
            drop(chunks);
            self.add_chunk(next);
        }
    }

    /// Moves `value` into the allocator and returns a reference to it.
    ///
    /// # Panics
    /// If `T` has drop glue: values are never dropped, so only types that
    /// don't need dropping are allowed.
    pub fn alloc<T>(&self, value: T) -> BumpRef<'_, T> {
        assert!(
            !std::mem::needs_drop::<T>(),
            "Bump::alloc only accepts types that don't need dropping"
        );
        let p = self.reserve(Layout::new::<T>()).cast::<T>();
        // SAFETY: the memory is fresh, aligned, big enough and used by no one
        // else, and it lives until `reset` or drop, which need `&mut self`.
        unsafe {
            p.as_ptr().write(value);
            BumpRef::new(p)
        }
    }

    /// Copies a slice into the allocator.
    pub fn alloc_slice_copy<T: Copy>(&self, src: &[T]) -> BumpRef<'_, [T]> {
        let layout = Layout::array::<T>(src.len()).expect("slice too large");
        let p = self.reserve(layout).cast::<T>();
        // SAFETY: as in `alloc`; `src` cannot overlap fresh memory.
        unsafe {
            std::ptr::copy_nonoverlapping(src.as_ptr(), p.as_ptr(), src.len());
            BumpRef::new(NonNull::slice_from_raw_parts(p, src.len()))
        }
    }

    /// Copies a string into the allocator.
    pub fn alloc_str(&self, s: &str) -> BumpRef<'_, str> {
        let bytes = self.alloc_slice_copy(s.as_bytes());
        let raw: *mut [u8] = std::ptr::from_mut(bytes.into_mut());
        let ptr = NonNull::new(raw as *mut str).expect("non-null");
        // SAFETY: the bytes were copied from a `str`, and the allocation is
        // still owned by `self`.
        unsafe { BumpRef::new(ptr) }
    }

    /// Builds a slice from an iterator of known length.
    ///
    /// # Panics
    /// If the iterator yields a different number of items than it reported,
    /// or if `T` needs dropping.
    pub fn alloc_slice_fill_iter<T, I>(&self, iter: I) -> BumpRef<'_, [T]>
    where
        I: IntoIterator<Item = T>,
        I::IntoIter: ExactSizeIterator,
    {
        assert!(
            !std::mem::needs_drop::<T>(),
            "Bump only accepts types that don't need dropping"
        );
        let mut iter = iter.into_iter();
        let len = iter.len();
        let layout = Layout::array::<T>(len).expect("slice too large");
        let p = self.reserve(layout).cast::<T>();
        for i in 0..len {
            let v = iter
                .next()
                .expect("iterator yielded fewer items than its len");
            // SAFETY: `i < len`, inside the reserved block.
            unsafe { p.as_ptr().add(i).write(v) };
        }
        assert!(
            iter.next().is_none(),
            "iterator yielded more items than its len"
        );
        // SAFETY: all `len` items were written.
        unsafe { BumpRef::new(NonNull::slice_from_raw_parts(p, len)) }
    }

    /// Frees everything except the largest chunk, which is reused.
    pub fn reset(&mut self) {
        let chunks = self.chunks.get_mut();
        chunks.sort_by_key(|c| c.layout.size());
        let keep = chunks.pop().expect("always one chunk");
        for c in chunks.drain(..) {
            // SAFETY: allocated in `add_chunk` with this layout.
            unsafe { alloc::dealloc(c.ptr.as_ptr(), c.layout) };
        }
        chunks.push(keep);
        self.used.set(0);
        self.allocated.set(0);
    }
}

impl Drop for Bump {
    fn drop(&mut self) {
        for c in self.chunks.get_mut().drain(..) {
            // SAFETY: allocated in `add_chunk` with this layout.
            unsafe { alloc::dealloc(c.ptr.as_ptr(), c.layout) };
        }
    }
}

/// A unique reference to a value inside a [`Bump`], usable like `&'a mut T`.
pub struct BumpRef<'a, T: ?Sized> {
    ptr: NonNull<T>,
    _marker: PhantomData<&'a mut T>,
}

impl<'a, T: ?Sized> BumpRef<'a, T> {
    /// # Safety
    /// `ptr` must point to a valid, initialized `T` that nothing else uses
    /// and that stays allocated for `'a`.
    unsafe fn new(ptr: NonNull<T>) -> Self {
        Self {
            ptr,
            _marker: PhantomData,
        }
    }

    /// Turns this into a plain `&'a mut T`.
    #[must_use]
    pub fn into_mut(self) -> &'a mut T {
        // SAFETY: see `new`; `self` is consumed, so the reference stays unique.
        unsafe { &mut *self.ptr.as_ptr() }
    }
}

impl<T: ?Sized> Deref for BumpRef<'_, T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: see `new`.
        unsafe { self.ptr.as_ref() }
    }
}

impl<T: ?Sized> DerefMut for BumpRef<'_, T> {
    fn deref_mut(&mut self) -> &mut T {
        // SAFETY: see `new`; `&mut self` makes the borrow unique.
        unsafe { self.ptr.as_mut() }
    }
}

impl<T: ?Sized + fmt::Debug> fmt::Debug for BumpRef<'_, T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        (**self).fmt(f)
    }
}

// SAFETY: a `BumpRef` behaves like `&mut T`.
unsafe impl<T: ?Sized + Send> Send for BumpRef<'_, T> {}
// SAFETY: a `BumpRef` behaves like `&mut T`.
unsafe impl<T: ?Sized + Sync> Sync for BumpRef<'_, T> {}
