//! A bounded, lock-free queue for exactly one producer and one consumer.

use std::cell::UnsafeCell;
use std::mem::MaybeUninit;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

struct Shared<T> {
    buf: Box<[UnsafeCell<MaybeUninit<T>>]>,
    /// Total items ever popped. Only the consumer writes it.
    head: AtomicUsize,
    /// Total items ever pushed. Only the producer writes it.
    tail: AtomicUsize,
    producer_gone: AtomicBool,
    consumer_gone: AtomicBool,
}

// SAFETY: the producer only writes slots in `head + len..` that the
// consumer can't read until `tail` is published, and the consumer only
// reads slots in `head..tail` that the producer won't touch until `head`
// moves past them. Items move between threads, so `T: Send` is required.
unsafe impl<T: Send> Send for Shared<T> {}
// SAFETY: see above; all shared access goes through the atomics.
unsafe impl<T: Send> Sync for Shared<T> {}

impl<T> Shared<T> {
    fn slot(&self, n: usize) -> *mut MaybeUninit<T> {
        self.buf[n % self.buf.len()].get()
    }
}

impl<T> Drop for Shared<T> {
    fn drop(&mut self) {
        let head = *self.head.get_mut();
        let tail = *self.tail.get_mut();
        for n in head..tail {
            // SAFETY: slots in head..tail hold initialised items, and we
            // have exclusive access in drop.
            unsafe { (*self.slot(n)).assume_init_drop() };
        }
    }
}

pub struct Producer<T> {
    shared: Arc<Shared<T>>,
}

pub struct Consumer<T> {
    shared: Arc<Shared<T>>,
}

/// Makes a queue holding at most `capacity` items.
///
/// # Panics
/// If `capacity` is 0.
#[must_use]
pub fn channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    assert!(capacity > 0, "capacity must be at least 1");
    let buf = (0..capacity)
        .map(|_| UnsafeCell::new(MaybeUninit::uninit()))
        .collect();
    let shared = Arc::new(Shared {
        buf,
        head: AtomicUsize::new(0),
        tail: AtomicUsize::new(0),
        producer_gone: AtomicBool::new(false),
        consumer_gone: AtomicBool::new(false),
    });
    (
        Producer {
            shared: Arc::clone(&shared),
        },
        Consumer { shared },
    )
}

impl<T> Producer<T> {
    /// Adds `value`, or gives it back if the queue is full.
    ///
    /// # Errors
    /// The value, when the queue is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let s = &*self.shared;
        let tail = s.tail.load(Ordering::Relaxed);
        let head = s.head.load(Ordering::Acquire);
        if tail - head == s.buf.len() {
            return Err(value);
        }
        // SAFETY: the slot is outside head..tail, so the consumer doesn't
        // read it, and only this producer writes slots.
        unsafe { (*s.slot(tail)).write(value) };
        s.tail.store(tail + 1, Ordering::Release);
        Ok(())
    }

    /// Items waiting to be popped.
    #[must_use]
    pub fn len(&self) -> usize {
        let s = &*self.shared;
        s.tail.load(Ordering::Relaxed) - s.head.load(Ordering::Acquire)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        self.shared.buf.len()
    }

    /// Whether the consumer has been dropped.
    #[must_use]
    pub fn is_abandoned(&self) -> bool {
        self.shared.consumer_gone.load(Ordering::Acquire)
    }
}

impl<T> Consumer<T> {
    /// Removes the oldest item.
    pub fn pop(&mut self) -> Option<T> {
        let s = &*self.shared;
        let head = s.head.load(Ordering::Relaxed);
        let tail = s.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        // SAFETY: head < tail, so the producer initialised this slot and
        // published it with the Release store we just Acquired.
        let value = unsafe { (*s.slot(head)).assume_init_read() };
        s.head.store(head + 1, Ordering::Release);
        Some(value)
    }

    /// The oldest item, without removing it.
    #[must_use]
    pub fn peek(&self) -> Option<&T> {
        let s = &*self.shared;
        let head = s.head.load(Ordering::Relaxed);
        let tail = s.tail.load(Ordering::Acquire);
        if head == tail {
            return None;
        }
        // SAFETY: as in `pop`; the item stays in place until this consumer
        // pops it, which needs `&mut self`.
        Some(unsafe { (*s.slot(head)).assume_init_ref() })
    }

    #[must_use]
    pub fn len(&self) -> usize {
        let s = &*self.shared;
        s.tail.load(Ordering::Acquire) - s.head.load(Ordering::Relaxed)
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Whether the producer has been dropped (items may still be waiting).
    #[must_use]
    pub fn is_abandoned(&self) -> bool {
        self.shared.producer_gone.load(Ordering::Acquire)
    }
}

impl<T> Drop for Producer<T> {
    fn drop(&mut self) {
        self.shared.producer_gone.store(true, Ordering::Release);
    }
}

impl<T> Drop for Consumer<T> {
    fn drop(&mut self) {
        self.shared.consumer_gone.store(true, Ordering::Release);
    }
}

impl<T> Iterator for Consumer<T> {
    type Item = T;

    /// Pops the next item; `None` when the queue is momentarily empty.
    fn next(&mut self) -> Option<T> {
        self.pop()
    }
}
