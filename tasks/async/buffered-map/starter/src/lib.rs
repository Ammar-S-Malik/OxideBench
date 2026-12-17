//! Run async work over a list of items with bounded concurrency.

use std::future::Future;
use std::time::Duration;

/// Runs `f(item)` for every item, with at most `limit` running at once, and
/// returns the outputs in the order of `items`. `f` is called only when a
/// slot is free, in item order. Each call's future is spawned as a tokio
/// task.
///
/// # Panics
/// If `limit` is 0, or if a task panics (the panic is passed on).
pub async fn buffered_map<T, R, F, Fut>(items: Vec<T>, limit: usize, f: F) -> Vec<R>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = R> + Send + 'static,
    R: Send + 'static,
{
    let _ = (items, limit, f);
    todo!()
}

/// Like [`buffered_map`] for fallible work. On the first error (in
/// completion order) it starts no more work, cancels every task still
/// running, and returns that error.
///
/// # Errors
/// The first error any call returns.
///
/// # Panics
/// If `limit` is 0, or if a task panics.
pub async fn try_buffered_map<T, R, E, F, Fut>(
    items: Vec<T>,
    limit: usize,
    f: F,
) -> Result<Vec<R>, E>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = Result<R, E>> + Send + 'static,
    R: Send + 'static,
    E: Send + 'static,
{
    let _ = (items, limit, f);
    todo!()
}

/// Like [`buffered_map`], but each call gets at most `each` to finish;
/// calls that take longer give `None` (and are cancelled).
///
/// # Panics
/// If `limit` is 0, or if a task panics.
pub async fn buffered_map_timeout<T, R, F, Fut>(
    items: Vec<T>,
    limit: usize,
    each: Duration,
    f: F,
) -> Vec<Option<R>>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = R> + Send + 'static,
    R: Send + 'static,
{
    let _ = (items, limit, each, f);
    todo!()
}
