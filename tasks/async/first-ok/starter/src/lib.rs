use std::fmt;
use std::future::Future;
use std::time::Duration;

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
    let _ = (futures, deadline);
    todo!()
}
