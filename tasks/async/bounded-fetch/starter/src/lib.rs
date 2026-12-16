use std::future::Future;
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FetchError {
    /// The fetch function reported an error.
    Failed(String),
    /// The call took longer than the per-call limit.
    Timeout,
    /// The call panicked.
    Panicked,
}

pub async fn fetch_all<F, Fut, T>(
    ids: Vec<u32>,
    limit: usize,
    per_call: Duration,
    fetch: F,
) -> Vec<Result<T, FetchError>>
where
    F: Fn(u32) -> Fut + Send + Sync + 'static,
    Fut: Future<Output = Result<T, FetchError>> + Send + 'static,
    T: Send + 'static,
{
    let _ = (ids, limit, per_call, fetch);
    todo!()
}
