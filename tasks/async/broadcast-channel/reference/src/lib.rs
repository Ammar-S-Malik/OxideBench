//! A bounded multi-producer, multi-consumer broadcast channel.

use std::collections::VecDeque;
use std::fmt;
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::task::{Context, Poll, Waker};

struct State<T> {
    buf: VecDeque<T>,
    /// Sequence number of the next message to be sent.
    next_seq: u64,
    capacity: usize,
    senders: usize,
    receivers: usize,
    wakers: Vec<Waker>,
}

impl<T> State<T> {
    fn oldest_seq(&self) -> u64 {
        self.next_seq - self.buf.len() as u64
    }

    fn wake_all(&mut self) {
        for w in self.wakers.drain(..) {
            w.wake();
        }
    }
}

struct Shared<T> {
    state: Mutex<State<T>>,
}

impl<T> Shared<T> {
    fn lock(&self) -> MutexGuard<'_, State<T>> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Returned by [`Sender::send`] when no receiver exists; gives the value back.
#[derive(Debug, PartialEq, Eq)]
pub struct SendError<T>(pub T);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecvError {
    /// The receiver fell behind and this many messages were dropped before
    /// it could see them. The next receive continues from the oldest
    /// message still buffered.
    Lagged(u64),
    /// Every sender is gone and this receiver has seen every message.
    Closed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TryRecvError {
    Empty,
    Lagged(u64),
    Closed,
}

impl fmt::Display for RecvError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lagged(n) => write!(f, "receiver lagged by {n} messages"),
            Self::Closed => f.write_str("channel closed"),
        }
    }
}

impl std::error::Error for RecvError {}

pub struct Sender<T> {
    shared: Arc<Shared<T>>,
}

pub struct Receiver<T> {
    shared: Arc<Shared<T>>,
    next: u64,
}

/// Creates a channel that buffers up to `capacity` messages. Every receiver
/// sees every message sent after it was created, unless it falls more than
/// `capacity` messages behind.
///
/// # Panics
/// If `capacity` is 0.
#[must_use]
pub fn channel<T: Clone>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    assert!(capacity > 0, "capacity must be at least 1");
    let shared = Arc::new(Shared {
        state: Mutex::new(State {
            buf: VecDeque::with_capacity(capacity),
            next_seq: 0,
            capacity,
            senders: 1,
            receivers: 1,
            wakers: Vec::new(),
        }),
    });
    (
        Sender {
            shared: Arc::clone(&shared),
        },
        Receiver { shared, next: 0 },
    )
}

impl<T: Clone> Sender<T> {
    /// Sends to every current receiver and returns how many there are.
    ///
    /// # Errors
    /// If there are no receivers; the value is given back.
    pub fn send(&self, value: T) -> Result<usize, SendError<T>> {
        let mut st = self.shared.lock();
        if st.receivers == 0 {
            return Err(SendError(value));
        }
        if st.buf.len() == st.capacity {
            st.buf.pop_front();
        }
        st.buf.push_back(value);
        st.next_seq += 1;
        st.wake_all();
        Ok(st.receivers)
    }

    /// A new receiver that sees only messages sent from now on.
    #[must_use]
    pub fn subscribe(&self) -> Receiver<T> {
        let mut st = self.shared.lock();
        st.receivers += 1;
        let next = st.next_seq;
        drop(st);
        Receiver {
            shared: Arc::clone(&self.shared),
            next,
        }
    }

    #[must_use]
    pub fn receiver_count(&self) -> usize {
        self.shared.lock().receivers
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        self.shared.lock().senders += 1;
        Self {
            shared: Arc::clone(&self.shared),
        }
    }
}

impl<T> Drop for Sender<T> {
    fn drop(&mut self) {
        let mut st = self.shared.lock();
        st.senders -= 1;
        if st.senders == 0 {
            st.wake_all();
        }
    }
}

impl<T: Clone> Receiver<T> {
    /// Receives the next message without waiting.
    ///
    /// # Errors
    /// `Empty` if nothing new has been sent, `Lagged(n)` if `n` messages
    /// were missed, `Closed` once every sender is gone and nothing is left.
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
        let shared = Arc::clone(&self.shared);
        let st = shared.lock();
        self.take(&st).map_err(|e| match e {
            Some(RecvError::Lagged(n)) => TryRecvError::Lagged(n),
            Some(RecvError::Closed) => TryRecvError::Closed,
            None => TryRecvError::Empty,
        })
    }

    /// Waits for the next message.
    pub fn recv(&mut self) -> Recv<'_, T> {
        Recv { rx: self }
    }

    /// How many messages are waiting for this receiver.
    #[must_use]
    pub fn len(&self) -> usize {
        let st = self.shared.lock();
        let from = self.next.max(st.oldest_seq());
        usize::try_from(st.next_seq - from).expect("fits")
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// `Err(None)` means nothing to receive yet.
    fn take(&mut self, st: &State<T>) -> Result<T, Option<RecvError>> {
        let oldest = st.oldest_seq();
        if self.next < oldest {
            let missed = oldest - self.next;
            self.next = oldest;
            return Err(Some(RecvError::Lagged(missed)));
        }
        if self.next < st.next_seq {
            let i = usize::try_from(self.next - oldest).expect("fits");
            self.next += 1;
            return Ok(st.buf[i].clone());
        }
        if st.senders == 0 {
            Err(Some(RecvError::Closed))
        } else {
            Err(None)
        }
    }
}

impl<T> Clone for Receiver<T> {
    /// The clone starts at the same position as `self`.
    fn clone(&self) -> Self {
        self.shared.lock().receivers += 1;
        Self {
            shared: Arc::clone(&self.shared),
            next: self.next,
        }
    }
}

impl<T> Drop for Receiver<T> {
    fn drop(&mut self) {
        self.shared.lock().receivers -= 1;
    }
}

/// The future returned by [`Receiver::recv`].
pub struct Recv<'a, T> {
    rx: &'a mut Receiver<T>,
}

impl<T: Clone> Future for Recv<'_, T> {
    type Output = Result<T, RecvError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let this = self.get_mut();
        let shared = Arc::clone(&this.rx.shared);
        let mut st = shared.lock();
        match this.rx.take(&st) {
            Ok(v) => Poll::Ready(Ok(v)),
            Err(Some(e)) => Poll::Ready(Err(e)),
            Err(None) => {
                if !st.wakers.iter().any(|w| w.will_wake(cx.waker())) {
                    st.wakers.push(cx.waker().clone());
                }
                Poll::Pending
            }
        }
    }
}
