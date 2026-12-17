use std::cell::Cell;
use std::marker::PhantomData;
use std::mem::ManuallyDrop;
use std::ops::Deref;
use std::ptr::{self, NonNull};

struct RcBox<T> {
    strong: Cell<usize>,
    /// Number of `Weak`s, plus one while any `Rc` is alive.
    weak: Cell<usize>,
    value: ManuallyDrop<T>,
}

/// A single-threaded reference-counted pointer.
pub struct Rc<T> {
    ptr: NonNull<RcBox<T>>,
    _owns: PhantomData<RcBox<T>>,
}

/// A non-owning handle to an [`Rc`] allocation.
pub struct Weak<T> {
    /// `None` for a `Weak` made by [`Weak::new`].
    ptr: Option<NonNull<RcBox<T>>>,
    _owns: PhantomData<RcBox<T>>,
}

impl<T> Rc<T> {
    pub fn new(value: T) -> Self {
        let boxed = Box::new(RcBox {
            strong: Cell::new(1),
            weak: Cell::new(1),
            value: ManuallyDrop::new(value),
        });
        Self {
            ptr: NonNull::from(Box::leak(boxed)),
            _owns: PhantomData,
        }
    }

    fn strong(&self) -> &Cell<usize> {
        // SAFETY: the allocation stays alive while any `Rc` exists.
        unsafe { strong(self.ptr) }
    }

    fn weak(&self) -> &Cell<usize> {
        // SAFETY: the allocation stays alive while any `Rc` exists.
        unsafe { weak(self.ptr) }
    }

    #[must_use]
    pub fn strong_count(this: &Self) -> usize {
        this.strong().get()
    }

    #[must_use]
    pub fn weak_count(this: &Self) -> usize {
        this.weak().get() - 1
    }

    #[must_use]
    pub fn downgrade(this: &Self) -> Weak<T> {
        let weak = this.weak();
        weak.set(weak.get() + 1);
        Weak {
            ptr: Some(this.ptr),
            _owns: PhantomData,
        }
    }

    #[must_use]
    pub fn ptr_eq(a: &Self, b: &Self) -> bool {
        a.ptr == b.ptr
    }

    pub fn get_mut(this: &mut Self) -> Option<&mut T> {
        if Self::strong_count(this) == 1 && Self::weak_count(this) == 0 {
            // SAFETY: this is the only handle, so no other reference exists.
            Some(unsafe { &mut (*this.ptr.as_ptr()).value })
        } else {
            None
        }
    }

    pub fn try_unwrap(this: Self) -> Result<T, Self> {
        if Self::strong_count(&this) != 1 {
            return Err(this);
        }
        let this = ManuallyDrop::new(this);
        this.strong().set(0);
        // SAFETY: the last strong handle gives up the value exactly once; the
        // `ManuallyDrop` above stops `Drop` from dropping it again.
        let value = unsafe { ptr::read(&*(*this.ptr.as_ptr()).value) };
        // Release the implicit weak held by the strong handles.
        // SAFETY: `this.ptr` is valid and no strong handle is left.
        unsafe { release_weak(this.ptr) };
        Ok(value)
    }
}

impl<T: Clone> Rc<T> {
    pub fn make_mut(this: &mut Self) -> &mut T {
        if Self::get_mut(this).is_none() {
            *this = Self::new((**this).clone());
        }
        // SAFETY: `this` is now the only handle to its allocation.
        unsafe { &mut (*this.ptr.as_ptr()).value }
    }
}

/// Borrows only the strong count, never the whole box: the value may be
/// borrowed mutably (for example while it is being dropped).
///
/// # Safety
/// `ptr` must point to a live `RcBox`.
unsafe fn strong<'a, T>(ptr: NonNull<RcBox<T>>) -> &'a Cell<usize> {
    // SAFETY: the caller guarantees `ptr` is live.
    unsafe { &(*ptr.as_ptr()).strong }
}

/// Borrows only the weak count; see [`strong`].
///
/// # Safety
/// `ptr` must point to a live `RcBox`.
unsafe fn weak<'a, T>(ptr: NonNull<RcBox<T>>) -> &'a Cell<usize> {
    // SAFETY: the caller guarantees `ptr` is live.
    unsafe { &(*ptr.as_ptr()).weak }
}

/// Drops one weak count and frees the allocation when it reaches zero.
///
/// # Safety
/// `ptr` must point to a live `RcBox` whose weak count includes the one being
/// released, and the value must already have been dropped or moved out if
/// the count reaches zero.
unsafe fn release_weak<T>(ptr: NonNull<RcBox<T>>) {
    // SAFETY: the caller guarantees `ptr` is live.
    let weak = unsafe { weak(ptr) };
    let n = weak.get() - 1;
    weak.set(n);
    if n == 0 {
        // SAFETY: the allocation came from `Box::leak` and nothing refers to it.
        drop(unsafe { Box::from_raw(ptr.as_ptr()) });
    }
}

impl<T> Clone for Rc<T> {
    fn clone(&self) -> Self {
        let strong = self.strong();
        strong.set(strong.get() + 1);
        Self {
            ptr: self.ptr,
            _owns: PhantomData,
        }
    }
}

impl<T> Deref for Rc<T> {
    type Target = T;

    fn deref(&self) -> &T {
        // SAFETY: the value is alive while any `Rc` exists, and `&mut T`
        // is only handed out when this is the only handle.
        unsafe { &(*self.ptr.as_ptr()).value }
    }
}

impl<T> Drop for Rc<T> {
    fn drop(&mut self) {
        let strong = self.strong();
        let n = strong.get() - 1;
        strong.set(n);
        if n == 0 {
            // SAFETY: this was the last strong handle, so the value is dropped
            // exactly once and no `&T` from a `Rc` can still exist.
            unsafe { ManuallyDrop::drop(&mut (*self.ptr.as_ptr()).value) };
            // SAFETY: the value is gone; release the strong handles' weak.
            unsafe { release_weak(self.ptr) };
        }
    }
}

impl<T> Weak<T> {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            ptr: None,
            _owns: PhantomData,
        }
    }

    #[must_use]
    pub fn upgrade(&self) -> Option<Rc<T>> {
        let ptr = self.ptr?;
        // SAFETY: a `Weak` keeps the allocation alive.
        let strong = unsafe { strong(ptr) };
        let n = strong.get();
        if n == 0 {
            return None;
        }
        strong.set(n + 1);
        Some(Rc {
            ptr,
            _owns: PhantomData,
        })
    }

    #[must_use]
    pub fn strong_count(&self) -> usize {
        // SAFETY: a `Weak` keeps the allocation alive.
        self.ptr.map_or(0, |p| unsafe { strong(p) }.get())
    }
}

impl<T> Default for Weak<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> Clone for Weak<T> {
    fn clone(&self) -> Self {
        if let Some(p) = self.ptr {
            // SAFETY: a `Weak` keeps the allocation alive.
            let weak = unsafe { weak(p) };
            weak.set(weak.get() + 1);
        }
        Self {
            ptr: self.ptr,
            _owns: PhantomData,
        }
    }
}

impl<T> Drop for Weak<T> {
    fn drop(&mut self) {
        if let Some(p) = self.ptr {
            // SAFETY: this `Weak`'s count is part of the weak count; the value
            // is already gone if the count reaches zero, because the strong
            // handles hold one weak count until they drop the value.
            unsafe { release_weak(p) };
        }
    }
}
