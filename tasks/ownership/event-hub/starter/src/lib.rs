//! A single-threaded event bus. Subscriptions end when their handle is
//! dropped, and handlers may publish, subscribe or unsubscribe while an
//! event is being delivered.

/// A cheap-to-clone handle to the bus; clones share the same subscribers.
pub struct Bus<E> {
    _todo: std::marker::PhantomData<E>,
}

impl<E> Clone for Bus<E> {
    fn clone(&self) -> Self {
        todo!()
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
    _todo: std::marker::PhantomData<E>,
}

impl<E> Subscription<E> {
    pub fn cancel(self) {}

    /// Keeps the handler subscribed for as long as the bus lives.
    pub fn forget(self) {
        todo!()
    }
}

impl<E> Drop for Subscription<E> {
    fn drop(&mut self) {}
}

impl<E> Bus<E> {
    #[must_use]
    pub fn new() -> Self {
        todo!()
    }

    /// Adds a handler, called for every event published after this call
    /// (including events published later during the current delivery).
    pub fn subscribe(&self, handler: impl FnMut(&Bus<E>, &E) + 'static) -> Subscription<E> {
        let _ = handler;
        todo!()
    }

    /// Number of live subscriptions.
    #[must_use]
    pub fn subscribers(&self) -> usize {
        todo!()
    }

    /// Total handler calls made so far.
    #[must_use]
    pub fn delivered(&self) -> usize {
        todo!()
    }

    /// Delivers `event` to every current subscriber, in subscription order.
    /// If called from inside a handler, the event is queued and delivered
    /// after the current one finishes, so events are always seen in publish
    /// order. A handler removed during a delivery is not called again, even
    /// for the current event.
    pub fn publish(&self, event: E) {
        let _ = event;
        todo!()
    }
}
