use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Semaphore;
use tokio::task::JoinSet;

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
    let permits = Arc::new(Semaphore::new(limit.max(1)));
    let fetch = Arc::new(fetch);
    let mut set = JoinSet::new();
    let mut position = HashMap::new();
    for (i, id) in ids.iter().copied().enumerate() {
        let permits = Arc::clone(&permits);
        let fetch = Arc::clone(&fetch);
        let handle = set.spawn(async move {
            let _permit = permits
                .acquire_owned()
                .await
                .expect("semaphore is never closed");
            tokio::time::timeout(per_call, fetch(id))
                .await
                .unwrap_or(Err(FetchError::Timeout))
        });
        position.insert(handle.id(), i);
    }
    let mut results: Vec<Option<Result<T, FetchError>>> = ids.iter().map(|_| None).collect();
    while let Some(joined) = set.join_next_with_id().await {
        match joined {
            Ok((task, result)) => results[position[&task]] = Some(result),
            Err(e) => results[position[&e.id()]] = Some(Err(FetchError::Panicked)),
        }
    }
    results
        .into_iter()
        .map(|r| r.unwrap_or(Err(FetchError::Panicked)))
        .collect()
}
