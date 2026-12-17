//! A single-threaded event bus. Subscriptions end when their handle is
//! dropped, and handlers may publish, subscribe or unsubscribe while an
//! event is being delivered.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::{Rc, Weak};

type Handler<E> = Rc<RefCell<dyn FnMut(&Bus<E>, &E)>>;

struct Entry<E> {
    id: u64,
    handler: Handler<E>,
}

struct Inner<E> {
    subs: RefCell<Vec<Entry<E>>>,
    queue: RefCell<VecDeque<E>>,
    delivering: Cell<bool>,
    next_id: Cell<u64>,
    delivered: Cell<usize>,
}

/// Clears the "delivering" flag even if a handler panics.
struct Reset<'a>(&'a Cell<bool>);

impl Drop for Reset<'_> {
    fn drop(&mut self) {
        self.0.set(false);
    }
}

/// A cheap-to-clone handle to the bus; clones share the same subscribers.
pub struct Bus<E> {
    inner: Rc<Inner<E>>,
}

impl<E> Clone for Bus<E> {
    fn clone(&self) -> Self {
        Self {
            inner: Rc::clone(&self.inner),
        }
    }
}

impl<E> Default for Bus<E> {
    fn default() -> Self {
        Self::new()
    }
}

/// Keeps a handler subscribed. Dropping it (or calling `cancel`) removes
/// the handler; it does nothing if the bus is gone.
#[must_use = "dropping a Subscription unsubscribes immediately"]
pub struct Subscription<E> {
    bus: Weak<Inner<E>>,
    id: u64,
}

impl<E> Subscription<E> {
    pub fn cancel(self) {}

    /// Keeps the handler subscribed for as long as the bus lives.
    pub fn forget(self) {
        std::mem::forget(self);
    }
}

impl<E> Drop for Subscription<E> {
    fn drop(&mut self) {
        if let Some(inner) = self.bus.upgrade() {
            inner.subs.borrow_mut().retain(|e| e.id != self.id);
        }
    }
}

impl<E> Bus<E> {
    #[must_use]
    pub fn new() -> Self {
        Self {
            inner: Rc::new(Inner {
                subs: RefCell::new(Vec::new()),
                queue: RefCell::new(VecDeque::new()),
                delivering: Cell::new(false),
                next_id: Cell::new(0),
                delivered: Cell::new(0),
            }),
        }
    }

    /// Adds a handler, called for every event published after this call
    /// (including events published later during the current delivery).
    pub fn subscribe(&self, handler: impl FnMut(&Bus<E>, &E) + 'static) -> Subscription<E> {
        let id = self.inner.next_id.get();
        self.inner.next_id.set(id + 1);
        self.inner.subs.borrow_mut().push(Entry {
            id,
            handler: Rc::new(RefCell::new(handler)),
        });
        Subscription {
            bus: Rc::downgrade(&self.inner),
            id,
        }
    }

    /// Number of live subscriptions.
    #[must_use]
    pub fn subscribers(&self) -> usize {
        self.inner.subs.borrow().len()
    }

    /// Total handler calls made so far.
    #[must_use]
    pub fn delivered(&self) -> usize {
        self.inner.delivered.get()
    }

    /// Delivers `event` to every current subscriber, in subscription order.
    /// If called from inside a handler, the event is queued and delivered
    /// after the current one finishes, so events are always seen in publish
    /// order. A handler removed during a delivery is not called again, even
    /// for the current event.
    pub fn publish(&self, event: E) {
        self.inner.queue.borrow_mut().push_back(event);
        if self.inner.delivering.replace(true) {
            return;
        }
        let _reset = Reset(&self.inner.delivering);
        loop {
            let Some(event) = self.inner.queue.borrow_mut().pop_front() else {
                break;
            };
            let ids: Vec<u64> = self.inner.subs.borrow().iter().map(|e| e.id).collect();
            for id in ids {
                let handler = self
                    .inner
                    .subs
                    .borrow()
                    .iter()
                    .find(|e| e.id == id)
                    .map(|e| Rc::clone(&e.handler));
                if let Some(h) = handler {
                    self.inner.delivered.set(self.inner.delivered.get() + 1);
                    (h.borrow_mut())(self, &event);
                }
            }
        }
    }
}
