use std::fmt;
use std::future::Future;
use std::panic;
use std::time::Duration;

use tokio::task::JoinSet;

/// Why [`first_ok`] found no success.
#[derive(Debug, PartialEq, Eq)]
pub enum FirstOkError<E> {
    /// The list of futures was empty.
    Empty,
    /// Every future failed. The errors are in the order the futures were given.
    AllFailed(Vec<E>),
    /// The deadline passed first. The errors are those that arrived before
    /// it, in the order they arrived.
    TimedOut(Vec<E>),
}

impl<E: fmt::Debug> fmt::Display for FirstOkError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("no futures given"),
            Self::AllFailed(e) => write!(f, "all {} futures failed", e.len()),
            Self::TimedOut(e) => write!(f, "timed out after {} failures", e.len()),
        }
    }
}

/// Runs every future at once as its own Tokio task and returns the first
/// `Ok` value. See the task description for the full rules.
pub async fn first_ok<T, E, F>(futures: Vec<F>, deadline: Duration) -> Result<T, FirstOkError<E>>
where
    F: Future<Output = Result<T, E>> + Send + 'static,
    T: Send + 'static,
    E: Send + 'static,
{
    if futures.is_empty() {
        return Err(FirstOkError::Empty);
    }
    let total = futures.len();
    let mut set = JoinSet::new();
    for (i, fut) in futures.into_iter().enumerate() {
        set.spawn(async move { (i, fut.await) });
    }
    let mut errors: Vec<(usize, E)> = Vec::new();
    let sleep = tokio::time::sleep(deadline);
    tokio::pin!(sleep);
    loop {
        tokio::select! {
            joined = set.join_next() => {
                match joined {
                    None => break,
                    Some(Ok((_, Ok(v)))) => return Ok(v),
                    Some(Ok((i, Err(e)))) => errors.push((i, e)),
                    Some(Err(join_err)) => {
                        if join_err.is_panic() {
                            panic::resume_unwind(join_err.into_panic());
                        }
                    }
                }
            }
            () = &mut sleep => {
                return Err(FirstOkError::TimedOut(errors.into_iter().map(|(_, e)| e).collect()));
            }
        }
    }
    debug_assert_eq!(errors.len(), total);
    errors.sort_by_key(|(i, _)| *i);
    Err(FirstOkError::AllFailed(
        errors.into_iter().map(|(_, e)| e).collect(),
    ))
}
