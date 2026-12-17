//! A bounded, lock-free queue for exactly one producer and one consumer.

use std::marker::PhantomData;

pub struct Producer<T> {
    _todo: PhantomData<T>,
}

pub struct Consumer<T> {
    _todo: PhantomData<T>,
}

/// Makes a queue holding at most `capacity` items.
///
/// # Panics
/// If `capacity` is 0.
#[must_use]
pub fn channel<T>(capacity: usize) -> (Producer<T>, Consumer<T>) {
    let _ = capacity;
    todo!()
}

impl<T> Producer<T> {
    /// Adds `value`, or gives it back if the queue is full.
    ///
    /// # Errors
    /// The value, when the queue is full.
    pub fn push(&mut self, value: T) -> Result<(), T> {
        let _ = value;
        todo!()
    }

    /// Items waiting to be popped.
    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    #[must_use]
    pub fn capacity(&self) -> usize {
        todo!()
    }

    /// Whether the consumer has been dropped.
    #[must_use]
    pub fn is_abandoned(&self) -> bool {
        todo!()
    }
}

impl<T> Consumer<T> {
    /// Removes the oldest item.
    pub fn pop(&mut self) -> Option<T> {
        todo!()
    }

    /// The oldest item, without removing it.
    #[must_use]
    pub fn peek(&self) -> Option<&T> {
        todo!()
    }

    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }

    /// Whether the producer has been dropped (items may still be waiting).
    #[must_use]
    pub fn is_abandoned(&self) -> bool {
        todo!()
    }
}

impl<T> Iterator for Consumer<T> {
    type Item = T;

    /// Pops the next item; `None` when the queue is momentarily empty.
    fn next(&mut self) -> Option<T> {
        self.pop()
    }
}
