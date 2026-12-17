//! Run async work over a list of items with bounded concurrency.

use std::future::Future;
use std::time::Duration;

use tokio::task::JoinSet;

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
    let wrapped = run(items, limit, f, |r| Ok::<R, std::convert::Infallible>(r)).await;
    match wrapped {
        Ok(v) => v,
        Err(never) => match never {},
    }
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
    run(items, limit, f, |r| r).await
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
    mut f: F,
) -> Vec<Option<R>>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = R> + Send + 'static,
    R: Send + 'static,
{
    buffered_map(items, limit, move |item| {
        let fut = f(item);
        async move { tokio::time::timeout(each, fut).await.ok() }
    })
    .await
}

async fn run<T, O, R, E, F, Fut, C>(
    items: Vec<T>,
    limit: usize,
    mut f: F,
    check: C,
) -> Result<Vec<R>, E>
where
    F: FnMut(T) -> Fut,
    Fut: Future<Output = O> + Send + 'static,
    O: Send + 'static,
    C: Fn(O) -> Result<R, E>,
{
    assert!(limit > 0, "limit must be at least 1");
    let total = items.len();
    let mut pending = items.into_iter().enumerate();
    let mut out: Vec<Option<R>> = std::iter::repeat_with(|| None).take(total).collect();
    let mut set = JoinSet::new();
    loop {
        while set.len() < limit {
            let Some((i, item)) = pending.next() else {
                break;
            };
            let fut = f(item);
            set.spawn(async move { (i, fut.await) });
        }
        let Some(joined) = set.join_next().await else {
            break;
        };
        let (i, value) = match joined {
            Ok(pair) => pair,
            Err(e) => std::panic::resume_unwind(e.into_panic()),
        };
        match check(value) {
            Ok(r) => out[i] = Some(r),
            Err(e) => {
                set.abort_all();
                return Err(e);
            }
        }
    }
    Ok(out
        .into_iter()
        .map(|r| r.expect("every item ran"))
        .collect())
}
