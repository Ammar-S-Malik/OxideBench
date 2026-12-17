use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A first-come, first-served async semaphore for one thread.
pub struct Semaphore {
    permits: usize,
}

/// A permit; dropping it frees the permit.
pub struct Permit<'a> {
    _sem: PhantomData<&'a Semaphore>,
}

/// Future returned by `Semaphore::acquire`.
pub struct Acquire<'a> {
    _sem: PhantomData<&'a Semaphore>,
}

impl Semaphore {
    #[must_use]
    pub fn new(permits: usize) -> Self {
        Self { permits }
    }

    #[must_use]
    pub fn available(&self) -> usize {
        self.permits
    }

    #[must_use]
    pub fn try_acquire(&self) -> Option<Permit<'_>> {
        todo!()
    }

    #[must_use]
    pub fn acquire(&self) -> Acquire<'_> {
        todo!()
    }
}

impl<'a> Future for Acquire<'a> {
    type Output = Permit<'a>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Permit<'a>> {
        let _ = cx;
        todo!()
    }
}
