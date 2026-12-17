//! A task notification primitive for async code, using only the standard
//! library: one task waits with `notified().await`, another wakes it with
//! `notify_one()` or wakes everyone with `notify_waiters()`.

use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

#[derive(Debug, Default)]
pub struct Notify {
    // TODO: your state here.
}

/// Returned by `Notify::notified`. It joins the queue of waiters when it is
/// created, not when first polled.
#[derive(Debug)]
#[must_use = "futures do nothing unless polled"]
pub struct Notified<'a> {
    // TODO: your state here.
    _notify: PhantomData<&'a Notify>,
}

impl Notify {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// A future that completes once this waiter is notified.
    pub fn notified(&self) -> Notified<'_> {
        todo!()
    }

    /// Wakes the longest-waiting waiter that hasn't been notified yet. If
    /// there is none, stores a single permit (several calls still store one)
    /// that the next waiter to be polled consumes.
    pub fn notify_one(&self) {
        todo!()
    }

    /// Wakes every waiter that exists now. Stores no permit, so waiters
    /// created afterwards are unaffected.
    pub fn notify_waiters(&self) {
        todo!()
    }

    /// How many waiters are registered and not yet notified.
    #[must_use]
    pub fn waiting(&self) -> usize {
        todo!()
    }
}

impl Future for Notified<'_> {
    type Output = ();

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        let _ = cx;
        todo!()
    }
}
