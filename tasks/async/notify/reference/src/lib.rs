//! A task notification primitive for async code, using only the standard
//! library: one task waits with `notified().await`, another wakes it with
//! `notify_one()` or wakes everyone with `notify_waiters()`.

use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum State {
    Waiting,
    /// Picked by `notify_one`; must be passed on if dropped unfinished.
    One,
    /// Picked by `notify_waiters`.
    All,
}

#[derive(Debug)]
struct Waiter {
    id: u64,
    state: State,
    waker: Option<Waker>,
}

#[derive(Debug, Default)]
struct Inner {
    permit: bool,
    next_id: u64,
    waiters: VecDeque<Waiter>,
}

#[derive(Debug, Default)]
pub struct Notify {
    inner: Mutex<Inner>,
}

/// Returned by `Notify::notified`. It joins the queue of waiters when it is
/// created, not when first polled.
#[derive(Debug)]
#[must_use = "futures do nothing unless polled"]
pub struct Notified<'a> {
    notify: &'a Notify,
    id: u64,
    done: bool,
}

impl Inner {
    /// Picks a waiter (or stores the permit) and returns the waker to call
    /// once the lock is released.
    fn notify_one(&mut self) -> Option<Waker> {
        let Some(w) = self.waiters.iter_mut().find(|w| w.state == State::Waiting) else {
            self.permit = true;
            return None;
        };
        w.state = State::One;
        w.waker.take()
    }
}

impl Notify {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    /// A future that completes once this waiter is notified.
    pub fn notified(&self) -> Notified<'_> {
        let mut inner = self.lock();
        let id = inner.next_id;
        inner.next_id += 1;
        inner.waiters.push_back(Waiter {
            id,
            state: State::Waiting,
            waker: None,
        });
        Notified {
            notify: self,
            id,
            done: false,
        }
    }

    /// Wakes the longest-waiting waiter that hasn't been notified yet. If
    /// there is none, stores a single permit (several calls still store one)
    /// that the next waiter to be polled consumes.
    pub fn notify_one(&self) {
        let waker = self.lock().notify_one();
        if let Some(waker) = waker {
            waker.wake();
        }
    }

    /// Wakes every waiter that exists now. Stores no permit, so waiters
    /// created afterwards are unaffected.
    pub fn notify_waiters(&self) {
        let mut wakers = Vec::new();
        let mut inner = self.lock();
        for w in &mut inner.waiters {
            if w.state == State::Waiting {
                w.state = State::All;
                wakers.extend(w.waker.take());
            }
        }
        drop(inner);
        for waker in wakers {
            waker.wake();
        }
    }

    /// How many waiters are registered and not yet notified.
    #[must_use]
    pub fn waiting(&self) -> usize {
        self.lock()
            .waiters
            .iter()
            .filter(|w| w.state == State::Waiting)
            .count()
    }
}

impl Future for Notified<'_> {
    type Output = ();

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<()> {
        if self.done {
            return Poll::Ready(());
        }
        let mut inner = self.notify.lock();
        let i = inner
            .waiters
            .iter()
            .position(|w| w.id == self.id)
            .expect("registered until done");
        if inner.waiters[i].state == State::Waiting && inner.permit {
            inner.permit = false;
            inner.waiters[i].state = State::One;
        }
        if inner.waiters[i].state == State::Waiting {
            inner.waiters[i].waker = Some(cx.waker().clone());
            return Poll::Pending;
        }
        inner.waiters.remove(i);
        drop(inner);
        self.done = true;
        Poll::Ready(())
    }
}

impl Drop for Notified<'_> {
    fn drop(&mut self) {
        if self.done {
            return;
        }
        let mut inner = self.notify.lock();
        let Some(i) = inner.waiters.iter().position(|w| w.id == self.id) else {
            return;
        };
        let w = inner.waiters.remove(i).expect("index is valid");
        let waker = if w.state == State::One {
            inner.notify_one()
        } else {
            None
        };
        drop(inner);
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}
