//! A doubly linked list with a mutable cursor.

use std::fmt;
use std::marker::PhantomData;
use std::ptr::NonNull;

struct Node<T> {
    value: T,
    prev: Link<T>,
    next: Link<T>,
}

type Link<T> = Option<NonNull<Node<T>>>;

/// A doubly linked list.
pub struct List<T> {
    head: Link<T>,
    tail: Link<T>,
    len: usize,
    _owns: PhantomData<Box<Node<T>>>,
}

// SAFETY: the list owns its nodes and values like `Box<T>` would, so it can
// move between threads whenever `T` can.
unsafe impl<T: Send> Send for List<T> {}
// SAFETY: `&List<T>` only hands out `&T`.
unsafe impl<T: Sync> Sync for List<T> {}

impl<T> List<T> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            head: None,
            tail: None,
            len: 0,
            _owns: PhantomData,
        }
    }

    /// Links a new node between `prev` and `next`.
    ///
    /// # Safety
    ///
    /// `prev` and `next` must be adjacent nodes of this list (`None` meaning
    /// the corresponding end).
    unsafe fn link_between(&mut self, value: T, prev: Link<T>, next: Link<T>) {
        let node = NonNull::from(Box::leak(Box::new(Node { value, prev, next })));
        // SAFETY: the caller guarantees `prev` and `next` are live nodes of
        // this list, and `&mut self` means nothing else is using them.
        unsafe {
            match prev {
                Some(p) => (*p.as_ptr()).next = Some(node),
                None => self.head = Some(node),
            }
            match next {
                Some(n) => (*n.as_ptr()).prev = Some(node),
                None => self.tail = Some(node),
            }
        }
        self.len += 1;
    }

    /// Unlinks `node`, frees it and returns its value.
    ///
    /// # Safety
    ///
    /// `node` must be a live node of this list.
    unsafe fn unlink(&mut self, node: NonNull<Node<T>>) -> T {
        // SAFETY: `node` came from `Box::leak` in `link_between` and is owned
        // by this list; after relinking its neighbours nothing points to it.
        unsafe {
            let boxed = Box::from_raw(node.as_ptr());
            match boxed.prev {
                Some(p) => (*p.as_ptr()).next = boxed.next,
                None => self.head = boxed.next,
            }
            match boxed.next {
                Some(n) => (*n.as_ptr()).prev = boxed.prev,
                None => self.tail = boxed.prev,
            }
            self.len -= 1;
            boxed.value
        }
    }

    pub fn push_front(&mut self, value: T) {
        // SAFETY: nothing comes before the head.
        unsafe { self.link_between(value, None, self.head) };
    }

    pub fn push_back(&mut self, value: T) {
        // SAFETY: nothing comes after the tail.
        unsafe { self.link_between(value, self.tail, None) };
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let node = self.head?;
        // SAFETY: the head is a live node of this list.
        Some(unsafe { self.unlink(node) })
    }

    pub fn pop_back(&mut self) -> Option<T> {
        let node = self.tail?;
        // SAFETY: the tail is a live node of this list.
        Some(unsafe { self.unlink(node) })
    }

    #[must_use]
    pub fn front(&self) -> Option<&T> {
        // SAFETY: the head is live for as long as `&self` is borrowed.
        self.head.map(|n| unsafe { &(*n.as_ptr()).value })
    }

    #[must_use]
    pub fn back(&self) -> Option<&T> {
        // SAFETY: the tail is live for as long as `&self` is borrowed.
        self.tail.map(|n| unsafe { &(*n.as_ptr()).value })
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
    pub fn iter(&self) -> Iter<'_, T> {
        Iter {
            head: self.head,
            tail: self.tail,
            len: self.len,
            _list: PhantomData,
        }
    }

    pub fn iter_mut(&mut self) -> IterMut<'_, T> {
        IterMut {
            head: self.head,
            tail: self.tail,
            len: self.len,
            _list: PhantomData,
        }
    }

    pub fn cursor_front_mut(&mut self) -> CursorMut<'_, T> {
        CursorMut {
            current: self.head,
            index: 0,
            list: self,
        }
    }
}

impl<T> Drop for List<T> {
    fn drop(&mut self) {
        while self.pop_front().is_some() {}
    }
}

impl<T> Default for List<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: fmt::Debug> fmt::Debug for List<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list().entries(self.iter()).finish()
    }
}

impl<T> FromIterator<T> for List<T> {
    fn from_iter<I: IntoIterator<Item = T>>(iter: I) -> Self {
        let mut list = Self::new();
        for v in iter {
            list.push_back(v);
        }
        list
    }
}

impl<'a, T> IntoIterator for &'a List<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;

    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

/// Iterator over `&T`, front to back.
pub struct Iter<'a, T> {
    head: Link<T>,
    tail: Link<T>,
    len: usize,
    _list: PhantomData<&'a T>,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<&'a T> {
        if self.len == 0 {
            return None;
        }
        let node = self.head?;
        self.len -= 1;
        // SAFETY: the node is live while the list is borrowed for `'a`, and
        // `len` stops the iterator before it meets the other end.
        unsafe {
            self.head = (*node.as_ptr()).next;
            Some(&(*node.as_ptr()).value)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a, T> DoubleEndedIterator for Iter<'a, T> {
    fn next_back(&mut self) -> Option<&'a T> {
        if self.len == 0 {
            return None;
        }
        let node = self.tail?;
        self.len -= 1;
        // SAFETY: as in `next`, from the other end.
        unsafe {
            self.tail = (*node.as_ptr()).prev;
            Some(&(*node.as_ptr()).value)
        }
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

/// Iterator over `&mut T`, front to back.
pub struct IterMut<'a, T> {
    head: Link<T>,
    tail: Link<T>,
    len: usize,
    _list: PhantomData<&'a mut T>,
}

impl<'a, T> Iterator for IterMut<'a, T> {
    type Item = &'a mut T;

    fn next(&mut self) -> Option<&'a mut T> {
        if self.len == 0 {
            return None;
        }
        let node = self.head?;
        self.len -= 1;
        // SAFETY: the list is mutably borrowed for `'a`, and each node is
        // yielded once, so the references never overlap.
        unsafe {
            self.head = (*node.as_ptr()).next;
            Some(&mut (*node.as_ptr()).value)
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.len, Some(self.len))
    }
}

impl<'a, T> DoubleEndedIterator for IterMut<'a, T> {
    fn next_back(&mut self) -> Option<&'a mut T> {
        if self.len == 0 {
            return None;
        }
        let node = self.tail?;
        self.len -= 1;
        // SAFETY: as in `next`, from the other end.
        unsafe {
            self.tail = (*node.as_ptr()).prev;
            Some(&mut (*node.as_ptr()).value)
        }
    }
}

impl<T> ExactSizeIterator for IterMut<'_, T> {}

/// A cursor that can edit the list around its position.
pub struct CursorMut<'a, T> {
    current: Link<T>,
    /// Index of `current`; equal to the list's length at the ghost.
    index: usize,
    list: &'a mut List<T>,
}

impl<T> CursorMut<'_, T> {
    pub fn current(&mut self) -> Option<&mut T> {
        // SAFETY: the node is live and the cursor holds the list's only
        // mutable borrow; the result borrows the cursor.
        self.current.map(|n| unsafe { &mut (*n.as_ptr()).value })
    }

    #[must_use]
    pub fn index(&self) -> Option<usize> {
        self.current.map(|_| self.index)
    }

    pub fn move_next(&mut self) {
        if let Some(n) = self.current {
            // SAFETY: `n` is a live node of the list.
            self.current = unsafe { (*n.as_ptr()).next };
            self.index += 1;
        } else {
            self.current = self.list.head;
            self.index = 0;
        }
    }

    pub fn move_prev(&mut self) {
        if let Some(n) = self.current {
            // SAFETY: `n` is a live node of the list.
            self.current = unsafe { (*n.as_ptr()).prev };
            self.index = if self.current.is_some() {
                self.index - 1
            } else {
                self.list.len
            };
        } else {
            self.current = self.list.tail;
            self.index = self.list.len.saturating_sub(1);
        }
    }

    pub fn insert_after(&mut self, value: T) {
        if let Some(n) = self.current {
            // SAFETY: `n` and its successor are adjacent nodes of the list.
            unsafe {
                let next = (*n.as_ptr()).next;
                self.list.link_between(value, Some(n), next);
            }
        } else {
            self.list.push_front(value);
            self.index = self.list.len;
        }
    }

    pub fn insert_before(&mut self, value: T) {
        if let Some(n) = self.current {
            // SAFETY: `n` and its predecessor are adjacent nodes of the list.
            unsafe {
                let prev = (*n.as_ptr()).prev;
                self.list.link_between(value, prev, Some(n));
            }
            self.index += 1;
        } else {
            self.list.push_back(value);
            self.index = self.list.len;
        }
    }

    pub fn remove_current(&mut self) -> Option<T> {
        let node = self.current?;
        // SAFETY: `node` is a live node of the list; we read its successor
        // before it is freed.
        let (next, value) = unsafe {
            let next = (*node.as_ptr()).next;
            (next, self.list.unlink(node))
        };
        self.current = next;
        if next.is_none() {
            self.index = self.list.len;
        }
        Some(value)
    }
}
