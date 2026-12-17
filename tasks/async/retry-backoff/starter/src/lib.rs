use std::future::Future;
use std::time::Duration;

/// A retry policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    pub initial: Duration,
    pub factor: u32,
    pub max_delay: Duration,
    pub max_attempts: u32,
}

/// Every attempt failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RetryError<E> {
    pub attempts: u32,
    /// The last attempt's error; `None` if no attempt was made.
    pub last: Option<E>,
}

/// Why one attempt of `retry_with_timeout` failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttemptError<E> {
    Failed(E),
    TimedOut,
}

impl Backoff {
    #[must_use]
    pub fn delays(&self) -> Vec<Duration> {
        todo!()
    }
}

pub async fn retry<T, E, F, Fut>(policy: &Backoff, op: F) -> Result<T, RetryError<E>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let _ = (policy, op);
    todo!()
}

pub async fn retry_with_timeout<T, E, F, Fut>(
    policy: &Backoff,
    per_attempt: Duration,
    op: F,
) -> Result<T, RetryError<AttemptError<E>>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let _ = (policy, per_attempt, op);
    todo!()
}
