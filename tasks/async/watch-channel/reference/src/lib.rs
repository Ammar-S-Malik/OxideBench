use std::collections::HashMap;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard};
use std::task::{Context, Poll, Waker};

/// The sender was dropped and there is no unseen value left.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Closed;

impl fmt::Display for Closed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("watch sender dropped")
    }
}

impl std::error::Error for Closed {}

struct State<T> {
    value: T,
    version: u64,
    closed: bool,
    receivers: usize,
    next_id: u64,
    wakers: HashMap<u64, Waker>,
}

struct Shared<T> {
    state: Mutex<State<T>>,
}

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

fn wake_all<T>(state: &mut State<T>) {
    for (_, w) in state.wakers.drain() {
        w.wake();
    }
}

pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
    id: u64,
    seen: u64,
}

#[must_use]
pub fn channel<T>(initial: T) -> (Sender<T>, Receiver<T>) {
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            value: initial,
            version: 0,
            closed: false,
            receivers: 1,
            next_id: 1,
            wakers: HashMap::new(),
        }),
    });
    let rx = Receiver {
        shared: Arc::clone(&shared),
        id: 0,
        seen: 0,
    };
    (Sender { shared }, rx)
}

impl<T> Sender<T> {
    pub fn send(&self, value: T) {
        let mut st = self.shared.lock();
        st.value = value;
        st.version += 1;
        wake_all(&mut st);
    }

    pub fn send_if_modified<F: FnOnce(&mut T) -> bool>(&self, f: F) -> bool {
        let mut st = self.shared.lock();
        let modified = f(&mut st.value);
        if modified {
            st.version += 1;
            wake_all(&mut st);
        }
        modified
    }

    #[must_use]
    pub fn receiver_count(&self) -> usize {
        self.shared.lock().receivers
    }

    #[must_use]
    pub fn subscribe(&self) -> Receiver<T> {
        let mut st = self.shared.lock();
        st.receivers += 1;
        let id = st.next_id;
        st.next_id += 1;
        let seen = st.version;
        drop(st);
        Receiver {
            shared: Arc::clone(&self.shared),
            id,
            seen,
        }
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut st = self.shared.lock();
        st.closed = true;
        wake_all(&mut st);
    }
}

impl<T: Clone> Receiver<T> {
    #[must_use]
    pub fn get(&self) -> T {
        self.shared.lock().value.clone()
    }

    pub fn get_and_mark(&mut self) -> T {
        let st = self.shared.lock();
        self.seen = st.version;
        st.value.clone()
    }
}

impl<T> Receiver<T> {
    pub fn has_changed(&self) -> Result<bool, Closed> {
        let st = self.shared.lock();
        if st.version > self.seen {
            Ok(true)
        } else if st.closed {
            Err(Closed)
        } else {
            Ok(false)
        }
    }

    pub fn changed(&mut self) -> Changed<'_, T> {
        Changed { rx: self }
    }
}

impl<T> Clone for Receiver<T> {
    fn clone(&self) -> Self {
        let mut st = self.shared.lock();
        st.receivers += 1;
        let id = st.next_id;
        st.next_id += 1;
        drop(st);
        Receiver {
            shared: Arc::clone(&self.shared),
            id,
            seen: self.seen,
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        let mut st = self.shared.lock();
        st.receivers -= 1;
        st.wakers.remove(&self.id);
    }
}

/// Future returned by [`Receiver::changed`].
pub struct Changed<'a, T> {
    rx: &'a mut Receiver<T>,
}

impl<T> Future for Changed<'_, T> {
    type Output = Result<(), Closed>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let mut st = this.rx.shared.lock();
        if st.version > this.rx.seen {
            this.rx.seen = st.version;
            st.wakers.remove(&this.rx.id);
            Poll::Ready(Ok(()))
        } else if st.closed {
            Poll::Ready(Err(Closed))
        } else {
            st.wakers.insert(this.rx.id, cx.waker().clone());
            Poll::Pending
        }
    }
}
