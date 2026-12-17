//! Small async helpers that need no runtime.

use std::future::Future;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

/// Polls `fut` once. Returns its output if it is ready, otherwise `None`.
pub fn now_or_never<F: Future>(fut: F) -> Option<F::Output> {
    let mut fut = pin!(fut);
    let mut cx = Context::from_waker(Waker::noop());
    match fut.as_mut().poll(&mut cx) {
        Poll::Ready(v) => Some(v),
        Poll::Pending => None,
    }
}

/// Calls `op` with attempt numbers `0, 1, ...` until it returns `Ok`, at
/// most `attempts` times. Returns the first `Ok` value, or every error in order.
///
/// # Errors
///
/// All the errors, if no attempt succeeded.
pub async fn retry<T, E>(
    attempts: usize,
    mut op: impl AsyncFnMut(usize) -> Result<T, E>,
) -> Result<T, Vec<E>> {
    let mut errors = Vec::new();
    for i in 0..attempts {
        match op(i).await {
            Ok(v) => return Ok(v),
            Err(e) => errors.push(e),
        }
    }
    Err(errors)
}

/// Calls `f` on each item in order, one at a time, and collects the outputs.
pub async fn map_all<T, U>(items: Vec<T>, mut f: impl AsyncFnMut(T) -> U) -> Vec<U> {
    let mut out = Vec::with_capacity(items.len());
    for item in items {
        out.push(f(item).await);
    }
    out
}
