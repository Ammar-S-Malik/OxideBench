//! A bounded multi-producer, multi-consumer broadcast channel.

use std::fmt;
use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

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
    _todo: PhantomData<T>,
}

pub struct Receiver<T> {
    _todo: PhantomData<T>,
}

/// Creates a channel that buffers up to `capacity` messages. Every receiver
/// sees every message sent after it was created, unless it falls more than
/// `capacity` messages behind.
///
/// # Panics
/// If `capacity` is 0.
#[must_use]
pub fn channel<T: Clone>(capacity: usize) -> (Sender<T>, Receiver<T>) {
    let _ = capacity;
    todo!()
}

impl<T: Clone> Sender<T> {
    /// Sends to every current receiver and returns how many there are.
    ///
    /// # Errors
    /// If there are no receivers; the value is given back.
    pub fn send(&self, value: T) -> Result<usize, SendError<T>> {
        let _ = value;
        todo!()
    }

    /// A new receiver that sees only messages sent from now on.
    #[must_use]
    pub fn subscribe(&self) -> Receiver<T> {
        todo!()
    }

    #[must_use]
    pub fn receiver_count(&self) -> usize {
        todo!()
    }
}

impl<T> Clone for Sender<T> {
    fn clone(&self) -> Self {
        todo!()
    }
}

impl<T: Clone> Receiver<T> {
    /// Receives the next message without waiting.
    ///
    /// # Errors
    /// `Empty` if nothing new has been sent, `Lagged(n)` if `n` messages
    /// were missed, `Closed` once every sender is gone and nothing is left.
    pub fn try_recv(&mut self) -> Result<T, TryRecvError> {
        todo!()
    }

    /// Waits for the next message.
    pub fn recv(&mut self) -> Recv<'_, T> {
        todo!()
    }

    /// How many messages are waiting for this receiver.
    #[must_use]
    pub fn len(&self) -> usize {
        todo!()
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        todo!()
    }
}

impl<T> Clone for Receiver<T> {
    /// The clone starts at the same position as `self`.
    fn clone(&self) -> Self {
        todo!()
    }
}

/// The future returned by [`Receiver::recv`].
pub struct Recv<'a, T> {
    _todo: PhantomData<&'a mut Receiver<T>>,
}

impl<T: Clone> Future for Recv<'_, T> {
    type Output = Result<T, RecvError>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let _ = cx;
        todo!()
    }
}
