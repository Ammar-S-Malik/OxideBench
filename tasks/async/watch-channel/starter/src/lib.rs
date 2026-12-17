use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

/// The sender was dropped and there is no unseen value left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("watch sender dropped")
    }
}

impl std::error::Error for Closed {}

pub struct Sender<T> {
    _todo: PhantomData<T>,
}

pub struct Receiver<T> {
    _todo: PhantomData<T>,
}

#[must_use]
pub fn channel<T>(initial: T) -> (Sender<T>, Receiver<T>) {
    let _ = initial;
    todo!()
}

impl<T> Sender<T> {
    pub fn send(&self, value: T) {
        let _ = value;
        todo!()
    }

    pub fn send_if_modified<F: FnOnce(&mut T) -> bool>(&self, f: F) -> bool {
        let _ = f;
        todo!()
    }

    #[must_use]
    pub fn receiver_count(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn subscribe(&self) -> Receiver<T> {
        todo!()
    }
}

impl<T: Clone> Receiver<T> {
    #[must_use]
    pub fn get(&self) -> T {
        todo!()
    }

    pub fn get_and_mark(&mut self) -> T {
        todo!()
    }
}

impl<T> Receiver<T> {
    pub fn has_changed(&self) -> Result<bool, Closed> {
        todo!()
    }

    pub fn changed(&mut self) -> Changed<'_, T> {
        Changed { rx: self }
    }
}

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}

/// Future returned by [`Receiver::changed`].
pub struct Changed<'a, T> {
    rx: &'a mut Receiver<T>,
}

impl<T> Future for Changed<'_, T> {
    type Output = Result<(), Closed>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = (&self.rx, cx);
        todo!()
    }
}
