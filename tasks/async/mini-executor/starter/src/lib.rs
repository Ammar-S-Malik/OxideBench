//! A small single-threaded executor: spawn tasks, join or abort them, and
//! run until a future completes. Wakers may be used from any thread.

use std::future::Future;
use std::marker::PhantomData;
use std::pin::Pin;
use std::task::{Context, Poll};

/// A handle to the executor; clones share it, so tasks can spawn tasks.
#[derive(Clone)]
pub struct Executor {
    _todo: PhantomData<std::rc::Rc<()>>,
}

impl Default for Executor {
    fn default() -> Self {
        Self::new()
    }
}

/// Resolves to `Some(output)` when the task finishes, or `None` if it was
/// aborted. Dropping the handle lets the task run on, detached.
pub struct JoinHandle<T> {
    _todo: PhantomData<std::rc::Rc<T>>,
}

impl<T> JoinHandle<T> {
    /// Whether the task has finished or been aborted.
    #[must_use]
    pub fn is_finished(&self) -> bool {
        todo!()
    }

    /// Stops the task: its future is dropped without being polled again.
    /// Does nothing if it already finished.
    pub fn abort(&self) {
        todo!()
    }
}

impl<T> Future for JoinHandle<T> {
    type Output = Option<T>;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<T>> {
        let _ = cx;
        todo!()
    }
}

impl Executor {
    #[must_use]
    pub fn new() -> Self {
        todo!()
    }

    /// Starts running `future` as a task the next time the executor runs.
    pub fn spawn<F>(&self, future: F) -> JoinHandle<F::Output>
    where
        F: Future + 'static,
        F::Output: 'static,
    {
        drop(future);
        todo!()
    }

    /// Number of tasks that have not finished or been aborted.
    #[must_use]
    pub fn active(&self) -> usize {
        todo!()
    }

    /// Polls woken tasks, oldest wake first, until none is ready. Returns
    /// how many polls it made.
    pub fn run_until_stalled(&self) -> usize {
        todo!()
    }

    /// Runs `future` to completion on this thread, running spawned tasks
    /// while it waits. Sleeps when nothing is ready until a waker fires.
    pub fn block_on<F: Future>(&self, future: F) -> F::Output {
        drop(future);
        todo!()
    }
}

/// Lets other ready tasks run before continuing.
pub fn yield_now() -> impl Future<Output = ()> {
    std::future::pending()
}
