//! A first-come, first-served async semaphore for a single thread.

use std::cell::RefCell;
use std::collections::VecDeque;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, Waker};

struct Waiter {
    id: u64,
    waker: Waker,
}

struct State {
    permits: usize,
    queue: VecDeque<Waiter>,
    next_id: u64,
}

impl State {
    /// Wakes the front waiter if it could take a permit now.
    fn wake_front(&self) {
        if self.permits > 0
            && let Some(front) = self.queue.front()
        {
            front.waker.wake_by_ref();
        }
    }
}

/// A first-come, first-served async semaphore for one thread.
pub struct Semaphore {
    state: RefCell<State>,
}

/// A permit; dropping it frees the permit.
pub struct Permit<'a> {
    sem: &'a Semaphore,
}

/// Future returned by `Semaphore::acquire`.
pub struct Acquire<'a> {
    sem: &'a Semaphore,
    /// Our place in the queue, once we have had to wait.
    id: Option<u64>,
}

impl Semaphore {
    #[must_use]
    pub fn new(permits: usize) -> Self {
        Self {
            state: RefCell::new(State {
                permits,
                queue: VecDeque::new(),
                next_id: 0,
            }),
        }
    }

    #[must_use]
    pub fn available(&self) -> usize {
        self.state.borrow().permits
    }

    #[must_use]
    pub fn try_acquire(&self) -> Option<Permit<'_>> {
        let mut state = self.state.borrow_mut();
        if state.permits > 0 && state.queue.is_empty() {
            state.permits -= 1;
            Some(Permit { sem: self })
        } else {
            None
        }
    }

    #[must_use]
    pub fn acquire(&self) -> Acquire<'_> {
        Acquire {
            sem: self,
            id: None,
        }
    }
}

impl Drop for Permit<'_> {
    fn drop(&mut self) {
        let mut state = self.sem.state.borrow_mut();
        state.permits += 1;
        state.wake_front();
    }
}

impl<'a> Future for Acquire<'a> {
    type Output = Permit<'a>;

    fn poll(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Permit<'a>> {
        let sem = self.sem;
        let mut state = sem.state.borrow_mut();
        match self.id {
            None => {
                if state.permits > 0 && state.queue.is_empty() {
                    state.permits -= 1;
                    return Poll::Ready(Permit { sem });
                }
                let id = state.next_id;
                state.next_id += 1;
                state.queue.push_back(Waiter {
                    id,
                    waker: cx.waker().clone(),
                });
                self.id = Some(id);
                Poll::Pending
            }
            Some(id) => {
                let at_front = state.queue.front().is_some_and(|w| w.id == id);
                if at_front && state.permits > 0 {
                    state.queue.pop_front();
                    state.permits -= 1;
                    state.wake_front();
                    self.id = None;
                    return Poll::Ready(Permit { sem });
                }
                if let Some(w) = state.queue.iter_mut().find(|w| w.id == id) {
                    w.waker.clone_from(cx.waker());
                }
                Poll::Pending
            }
        }
    }
}

impl Drop for Acquire<'_> {
    fn drop(&mut self) {
        if let Some(id) = self.id {
            let mut state = self.sem.state.borrow_mut();
            let was_front = state.queue.front().is_some_and(|w| w.id == id);
            state.queue.retain(|w| w.id != id);
            if was_front {
                state.wake_front();
            }
        }
    }
}
