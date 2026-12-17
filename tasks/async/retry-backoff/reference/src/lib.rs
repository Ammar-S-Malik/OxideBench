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
    /// The wait after the `k`th failure, for `k` from 1.
    fn delay_after(&self, k: u32) -> Duration {
        let mut d = self.initial.min(self.max_delay);
        for _ in 1..k {
            if d >= self.max_delay {
                break;
            }
            d = d
                .checked_mul(self.factor)
                .map_or(self.max_delay, |n| n.min(self.max_delay));
        }
        d
    }

    #[must_use]
    pub fn delays(&self) -> Vec<Duration> {
        (1..self.max_attempts)
            .map(|k| self.delay_after(k))
            .collect()
    }
}

pub async fn retry<T, E, F, Fut>(policy: &Backoff, mut op: F) -> Result<T, RetryError<E>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    let mut last = None;
    for attempt in 1..=policy.max_attempts {
        match op(attempt).await {
            Ok(v) => return Ok(v),
            Err(e) => last = Some(e),
        }
        if attempt < policy.max_attempts {
            tokio::time::sleep(policy.delay_after(attempt)).await;
        }
    }
    Err(RetryError {
        attempts: policy.max_attempts,
        last,
    })
}

pub async fn retry_with_timeout<T, E, F, Fut>(
    policy: &Backoff,
    per_attempt: Duration,
    mut op: F,
) -> Result<T, RetryError<AttemptError<E>>>
where
    F: FnMut(u32) -> Fut,
    Fut: Future<Output = Result<T, E>>,
{
    retry(policy, |attempt| {
        let fut = op(attempt);
        async move {
            match tokio::time::timeout(per_attempt, fut).await {
                Ok(Ok(v)) => Ok(v),
                Ok(Err(e)) => Err(AttemptError::Failed(e)),
                Err(_) => Err(AttemptError::TimedOut),
            }
        }
    })
    .await
}
